//! 服务器文件夹弹层：新建与重命名共用输入框，按 app 层状态决定提交动作。

use gpui_kit::*;

use crate::app::DiscordApp;
use crate::ui::create_dialog::dialog;

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{Size, Sizable};

pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    let creating = app.show_folder_create;
    let title = if creating {
        crate::i18n::t("新建服务器文件夹")
    } else {
        crate::i18n::t("重命名服务器文件夹")
    };
    let subtitle = if creating {
        crate::i18n::t("文件夹把服务器收进同一组；未加入文件夹的服务器仍单独显示。")
    } else {
        crate::i18n::t("重命名只影响显示名称，不会移动文件夹里的服务器。")
    };

    dialog(
        title,
        subtitle,
        "文件夹名称",
        if creating {
            crate::i18n::t("创建")
        } else {
            crate::i18n::t("保存")
        },
        IconName::FolderPlus,
        <Input as Sizable>::with_size(Input::new(&app.folder_input), Size::Large).w_full(),
        if creating {
            "create-server-folder"
        } else {
            "rename-server-folder"
        },
        move |this, window, cx| {
            if creating {
                this.create_server_folder(window, cx);
            } else {
                this.save_server_folder_rename(window, cx);
            }
        },
        move |this, _, cx| this.close_server_folder_dialog(cx),
        cx,
    )
}
