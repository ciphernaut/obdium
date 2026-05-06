use std::fs;

fn ensure_real_sqlite(path: &str) {
    let bytes = fs::read(path).unwrap_or_else(|err| {
        panic!(
            "Missing required database file `{path}`: {err}. Run `git lfs pull` and `git lfs checkout backend/data/*.sqlite` before building."
        )
    });

    if bytes.starts_with(b"version https://git-lfs.github.com/spec/v1") {
        panic!(
            "`{path}` is still a Git LFS pointer file. Run `git lfs pull` and `git lfs checkout backend/data/*.sqlite` before building."
        );
    }

}

fn main() {
    ensure_real_sqlite("./data/vpic.sqlite");
    ensure_real_sqlite("./data/model-pids.sqlite");
    ensure_real_sqlite("./data/code-descriptions.sqlite");

    tauri_build::build()
}
