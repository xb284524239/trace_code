use crate::{
    slint_gen_code::{AppData, Application, OutputCode},
    trace_code::TraceCode,
};
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use rfd::{AsyncFileDialog, AsyncMessageDialog, FileHandle, MessageButtons, MessageDialogResult, MessageLevel};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel, Weak};
use std::{
    path::PathBuf,
    rc::Rc,
    thread,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

pub fn gen_valid(category: SharedString, count: SharedString) -> Result<(u128, u32), String> {
    let category = category.trim();
    let count = count.trim();

    if category.is_empty() {
        return Err("【分类】不能为空, 且必须是 1000-9999 之间的数字".into());
    }
    let category_num = match category.parse::<u128>() {
        Ok(num) if (1000..=9999).contains(&num) => num,
        _ => return Err("【分类】不能为空, 且必须是 1000-9999 之间的数字".into()),
    };

    if count.is_empty() {
        return Err("【数量】不能为空, 且必须大于 0 小于 1 亿".into());
    }
    let count_num = match count.parse::<u32>() {
        Ok(num) if (1..=100_000_000).contains(&num) => num,
        _ => return Err("【数量】不能为空, 且必须大于 0 小于 1 亿".into()),
    };
    Ok((category_num, count_num))
}

#[allow(dead_code)]
pub fn alert<W: HasWindowHandle + HasDisplayHandle>(
    parent: &W,
    level: MessageLevel,
    title: impl Into<String>,
    text: impl Into<String>,
) -> impl Future<Output = MessageDialogResult> {
    AsyncMessageDialog::new()
        .set_parent(parent)
        .set_level(level)
        .set_title(title)
        .set_description(text)
        .set_buttons(MessageButtons::Ok)
        .show()
}

pub fn info<W: HasWindowHandle + HasDisplayHandle>(parent: &W, text: impl Into<String>) -> impl Future<Output = MessageDialogResult> {
    AsyncMessageDialog::new()
        .set_parent(parent)
        .set_level(MessageLevel::Info)
        .set_title("提示")
        .set_description(text)
        .set_buttons(MessageButtons::Ok)
        .show()
}

pub fn warn<W: HasWindowHandle + HasDisplayHandle>(parent: &W, text: impl Into<String>) -> impl Future<Output = MessageDialogResult> {
    AsyncMessageDialog::new()
        .set_parent(parent)
        .set_level(MessageLevel::Warning)
        .set_title("警告")
        .set_description(text)
        .set_buttons(MessageButtons::Ok)
        .show()
}

#[allow(dead_code)]
pub fn error<W: HasWindowHandle + HasDisplayHandle>(parent: &W, text: impl Into<String>) -> impl Future<Output = MessageDialogResult> {
    AsyncMessageDialog::new()
        .set_parent(parent)
        .set_level(MessageLevel::Error)
        .set_title("错误")
        .set_description(text)
        .set_buttons(MessageButtons::Ok)
        .show()
}

pub fn save_file<W: HasWindowHandle + HasDisplayHandle>(parent: &W, file_name: impl Into<String>) -> impl Future<Output = Option<FileHandle>> {
    AsyncFileDialog::new()
        .set_parent(parent)
        .set_title("另存为")
        .add_filter("文本文档", &["txt"])
        .set_directory(dirs::desktop_dir().unwrap_or_else(|| PathBuf::from(".")))
        .set_file_name(file_name)
        .save_file()
}

pub fn generate_code(app_weak: Weak<Application>) {
    let app = app_weak.unwrap();
    app.global::<AppData>().set_working(true);
    match gen_valid(app.global::<AppData>().get_category(), app.global::<AppData>().get_count()) {
        Ok((category, count)) => {
            let handle = app.window().window_handle();
            let file_name = format!("trace_code_{}.txt", SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis());
            slint::spawn_local(async move {
                // 弹出另存为对话框
                if let Some(file_handle) = save_file(&handle, file_name).await {
                    thread::spawn(move || {
                        // 生成追溯码
                        let now = Instant::now();
                        let file_path = file_handle.path().to_str().unwrap().to_string();
                        TraceCode::new().dump_async(category, count, file_path.as_str());
                        // 异步通知生成完毕
                        slint::invoke_from_event_loop(move || {
                            slint::spawn_local(async move {
                                info(
                                    &app_weak.unwrap().window().window_handle(),
                                    format!("【{count}】条追溯码已生成, 耗时:【{}ms】\n文件路径: {file_path}", now.elapsed().as_millis()),
                                )
                                .await;
                                let app = app_weak.unwrap();
                                let app_data = app.global::<AppData>();
                                app_data.set_category("".into());
                                app_data.set_count("".into());
                                app_data.set_working(false);
                            })
                            .unwrap();
                        })
                        .unwrap();
                    });
                } else {
                    app.global::<AppData>().set_working(false);
                }
            })
            .unwrap();
        }
        Err(text) => {
            slint::spawn_local(async move {
                warn(&app_weak.unwrap().window().window_handle(), text).await;
                app.global::<AppData>().set_working(false);
            })
            .unwrap();
        }
    }
}

pub fn verify_code(app_weak: Weak<Application>) {
    let app = app_weak.unwrap();
    app.global::<AppData>().set_working(true);
    let input = app.global::<AppData>().get_code_input();
    thread::spawn(move || {
        let trace_code = TraceCode::new();
        let output = input
            .lines() // 按行分割
            .take(100) // 限制最多处理100行
            .map(|s| {
                if trace_code.valid(s) {
                    OutputCode { valid: true, code: s.into() }
                } else {
                    OutputCode { valid: false, code: s.into() }
                }
            })
            .collect::<Vec<_>>();
        slint::invoke_from_event_loop(move || {
            let app = app_weak.unwrap();
            // 将数据传递至界面上
            app.global::<AppData>().set_code_output(ModelRc::from(Rc::new(VecModel::from(output))));
            app.global::<AppData>().set_working(false);
        })
        .unwrap();
    });
}
