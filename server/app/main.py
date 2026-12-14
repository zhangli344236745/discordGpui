import logging
from contextlib import asynccontextmanager

from fastapi import FastAPI, Request
from fastapi.middleware.cors import CORSMiddleware
from fastapi.responses import JSONResponse
from fastapi.staticfiles import StaticFiles

from app import ops
from app.api.v1 import api_router
from app.config import BASE_DIR, settings
from app.db import init_db
from app.errors import ApiError, api_error_handler
from app.realtime import outbox  # noqa: F401  注册 after_commit 广播监听
from app.realtime.bot_gateway import router as bot_gateway_router
from app.realtime.bus import close_bus, init_bus
from app.realtime.gateway import router as gateway_router
from app.services import calls as call_service
from app.services import (
    error_reporting,
    event_delivery,
    event_reminders,
    health_monitor,
    oncall_handoff,
    reminders,
    retention,
    scheduled_messages,
    status_expiry,
)
from app.services.mailer import init_mailer
from app.services.storage import init_storage

ops.install_json_logs()
log = logging.getLogger("server")


@asynccontextmanager
async def lifespan(app: FastAPI):  # noqa: ANN201
    settings.upload_dir.mkdir(parents=True, exist_ok=True)
    await init_db()
    init_mailer()
    init_storage()
    await init_bus()
    cleaner = retention.start()
    call_watchdog = call_service.start()
    reminder_task = reminders.start()
    status_task = status_expiry.start()
    scheduled_task = scheduled_messages.start()
    event_delivery_task = event_delivery.start()
    event_reminder_task = event_reminders.start()
    health_task = health_monitor.start()
    oncall_task = oncall_handoff.start()
    log.info("ready: %s", settings.database_url)
    try:
        yield
    finally:
        await retention.stop(cleaner)
        await call_service.stop(call_watchdog)
        await reminders.stop(reminder_task)
        await status_expiry.stop(status_task)
        await scheduled_messages.stop(scheduled_task)
        await event_delivery.stop(event_delivery_task)
        await event_reminders.stop(event_reminder_task)
        await health_monitor.stop(health_task)
        await oncall_handoff.stop(oncall_task)
        await close_bus()


def create_app() -> FastAPI:
    app = FastAPI(
        title="discord-gpui-server",
        version="0.1.0",
        description="Discord 风格桌面客户端的后端骨架。接口清单见 docs/backend-api.md。",
        lifespan=lifespan,
    )

    app.add_middleware(ops.RequestIdMiddleware)
    app.add_middleware(
        CORSMiddleware,
        allow_origins=settings.cors_origins,
        allow_credentials=True,
        allow_methods=["*"],
        allow_headers=["*"],
    )

    app.add_exception_handler(ApiError, api_error_handler)

    @app.middleware("http")
    async def security_headers(request: Request, call_next):  # noqa: ANN001
        response = await call_next(request)
        headers = response.headers
        headers.setdefault("X-Content-Type-Options", "nosniff")
        headers.setdefault("X-Frame-Options", "DENY")
        headers.setdefault("Referrer-Policy", "no-referrer")
        headers.setdefault(
            "Permissions-Policy",
            "camera=(self), microphone=(self), geolocation=(), interest-cohort=()",
        )
        headers.setdefault(
            "Content-Security-Policy",
            "default-src 'none'; frame-ancestors 'none'; base-uri 'none'",
        )
        headers.setdefault("X-Permitted-Cross-Domain-Policies", "none")
        if request.url.path.startswith(settings.api_prefix):
            headers.setdefault("Cache-Control", "no-store")
        forwarded = request.headers.get("x-forwarded-proto", "")
        if request.url.scheme == "https" or forwarded == "https":
            headers.setdefault(
                "Strict-Transport-Security",
                "max-age=31536000; includeSubDomains",
            )
        return response

    @app.exception_handler(Exception)
    async def unhandled(request: Request, exc: Exception) -> JSONResponse:  # noqa: ANN001
        log.exception("unhandled error on %s", request.url.path)
        trace_id, _span = ops.current_trace()
        await error_reporting.record(
            kind="unhandled",
            message=f"{type(exc).__name__}: {exc}",
            path=request.url.path,
            method=request.method,
            status=500,
            request_id=ops.current_request_id(),
            trace_id=trace_id,
        )
        return JSONResponse(
            status_code=500,
            content={
                "error": {
                    "code": "INTERNAL_ERROR",
                    "message": "服务端异常",
                    "field": None,
                    "request_id": request.headers.get("x-request-id", ""),
                }
            },
        )

    app.include_router(api_router, prefix=settings.api_prefix)
    app.include_router(gateway_router)
    app.include_router(bot_gateway_router)
    app.add_api_route("/metrics", ops.metrics_endpoint, include_in_schema=False)
    app.mount("/media", StaticFiles(directory=str(settings.upload_dir), check_dir=False), name="media")
    app.mount(
        "/catalog",
        StaticFiles(directory=str(BASE_DIR / "assets" / "catalog"), check_dir=False),
        name="catalog",
    )
    return app


app = create_app()
