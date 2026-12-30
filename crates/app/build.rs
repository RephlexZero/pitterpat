use std::path::{Path, PathBuf};

const MANIFEST: &str = r#"<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
<compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application>
<supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
</application></compatibility>
<trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges>
<requestedExecutionLevel level="asInvoker" uiAccess="false"/>
</requestedPrivileges></security></trustInfo>
</assembly>"#;

const PAGE: &str = "../web/dist-settings";

fn main() {
    embed_the_settings_page();
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../assets/pitterpat.ico");
    let target = |key: &str| std::env::var(key).unwrap_or_default();
    if target("CARGO_CFG_TARGET_OS") != "windows" {
        return;
    }
    let mut details = winresource::WindowsResource::new();
    details
        .set_icon("../../assets/pitterpat.ico")
        .set_manifest(MANIFEST)
        .set("ProductName", "Pitterpat")
        .set("FileDescription", "Pitterpat, a small animal that follows your cursor")
        .set("CompanyName", "Pitterpat, open source")
        .set("InternalName", "pitterpat")
        .set("OriginalFilename", "pitterpat.exe")
        .set("LegalCopyright", "Free software under the GNU GPL, version 3")
        .set("Comments", "https://github.com/RephlexZero/pitterpat");
    let done = details.compile();
    if target("CARGO_CFG_TARGET_ENV") == "msvc" {
        done.expect("the program's name, version and icon");
    }
}

fn embed_the_settings_page() {
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("cargo names the folder"));
    let page = root.join(PAGE);
    let is_built = page.join("index.html").is_file();
    println!("cargo:rerun-if-changed={}", if is_built { PAGE } else { "../web" });
    let mut files = Vec::new();
    if is_built {
        gather(&page, "", &mut files);
    } else {
        println!("cargo:warning=no settings page, run: trunk build --config crates/web/Settings.toml");
    }
    files.sort();
    let rows: String =
        files.iter().map(|(name, path)| format!("({name:?}, include_bytes!({path:?})),\n")).collect();
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("cargo names a folder for this"));
    let table = format!("pub const FILES: &[(&str, &[u8])] = &[\n{rows}];\n");
    std::fs::write(out.join("page.rs"), table).expect("the list of the page's files");
}

fn gather(folder: &Path, before: &str, files: &mut Vec<(String, PathBuf)>) {
    for entry in std::fs::read_dir(folder).expect("the settings page").flatten() {
        let name = format!("{before}{}", entry.file_name().to_string_lossy());
        if entry.path().is_dir() {
            gather(&entry.path(), &format!("{name}/"), files);
        } else {
            files.push((name, entry.path()));
        }
    }
}
