//! Compiles the bridge and embeds everything under `control-surface/{qml,assets}`.
use cxx_qt_build::{CxxQtBuilder, QResource, QResources, QmlModule};
use qt_build_utils::QResourceFile;
use std::{fs, path::Path};

const SURFACE: &str = "../../control-surface";

/// Every file below `folder`, addressed by its path inside the surface directory.
fn collect(folder: &Path, files: &mut Vec<QResourceFile>) {
    println!("cargo::rerun-if-changed={}", folder.display());
    for entry in fs::read_dir(folder).expect("control-surface is missing") {
        let path = entry.expect("unreadable entry").path();
        if path.is_dir() {
            collect(&path, files);
        } else {
            let alias = path.strip_prefix(SURFACE).expect("inside the surface");
            let alias = alias.to_string_lossy().replace('\\', "/");
            files.push(QResourceFile::new(&path).alias(alias));
        }
    }
}

fn main() {
    let mut files = Vec::new();
    for folder in ["qml", "assets"] {
        collect(&Path::new(SURFACE).join(folder), &mut files);
    }
    CxxQtBuilder::new_qml_module(QmlModule::new("com.pulse3d.backend"))
        .files(["src/bridge.rs"])
        .qt_module("Quick")
        .qt_module("QuickControls2")
        .qt_module("Widgets")
        .qrc_resources(QResources::new().resource(QResource::new().prefix("/ui").files(files)))
        .build();

    #[cfg(windows)]
    {
        // Qt uses the icon named IDI_ICON1 for its windows as well.
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon_with_id(&format!("{SURFACE}/assets/icons/icon.ico"), "IDI_ICON1");
        let manifest = "../../platform/windows/pulse3d-control-center.manifest";
        println!("cargo::rerun-if-changed={manifest}");
        resource.set_manifest_file(manifest);
        resource.compile().expect("Windows resources");
    }
}
