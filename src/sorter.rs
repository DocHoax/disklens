use crate::models::{DirInfo, FileInfo, SortBy, SortOrder};

pub fn sort_files(files: &mut [FileInfo], sort_by: SortBy, order: SortOrder) {
    files.sort_by(|a, b| {
        let cmp = match sort_by {
            SortBy::Size => a.size_bytes.cmp(&b.size_bytes),
            SortBy::Name | SortBy::Path => {
                let name_a = std::path::Path::new(&a.path)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(&a.path);
                let name_b = std::path::Path::new(&b.path)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(&b.path);
                name_a.cmp(name_b)
            }
        };
        match order {
            SortOrder::Asc => cmp,
            SortOrder::Desc => cmp.reverse(),
        }
    });
}

pub fn sort_dirs(dirs: &mut [DirInfo], sort_by: SortBy, order: SortOrder) {
    dirs.sort_by(|a, b| {
        let cmp = match sort_by {
            SortBy::Size => a.size_bytes.cmp(&b.size_bytes),
            SortBy::Name | SortBy::Path => {
                let name_a = std::path::Path::new(&a.path)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(&a.path);
                let name_b = std::path::Path::new(&b.path)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(&b.path);
                name_a.cmp(name_b)
            }
        };
        match order {
            SortOrder::Asc => cmp,
            SortOrder::Desc => cmp.reverse(),
        }
    });
}
