// Test-only paths and cleanup. Production persistence is unchanged.
pub fn path(prefix: &str) -> String {
    std::env::temp_dir()
        .join(format!("{prefix}-{}.db", uuid::Uuid::new_v4()))
        .to_string_lossy()
        .replace('\\', "/")
}

pub async fn remove(path: impl AsRef<std::path::Path>) {
    // Dropping a SQLx pool schedules connection shutdown. Give its background
    // close task time to release Windows file handles before deleting the fixture.
    for attempt in 0..100 {
        match std::fs::remove_file(path.as_ref()) {
            Ok(()) => return,
            Err(error)
                if attempt < 99
                    && (matches!(
                        error.kind(),
                        std::io::ErrorKind::PermissionDenied | std::io::ErrorKind::WouldBlock
                    ) || (cfg!(windows) && matches!(error.raw_os_error(), Some(32 | 33)))) =>
            {
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            }
            Err(error) => panic!("Cannot remove disposable test database: {error}"),
        }
    }
}
