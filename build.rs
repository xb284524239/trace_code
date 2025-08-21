fn main() {
    slint_build::compile("slint/ui/application.slint").unwrap();
    // 2、处理 windows rc 资源文件
    let _ = embed_resource::compile("win-resource.rc", embed_resource::NONE);
}
