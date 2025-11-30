use directories::ProjectDirs;
use std::path::PathBuf;

pub fn get_config_dir() -> Option<PathBuf> {
    ProjectDirs::from("dev", "lunacat", "plonka").map(|x| x.config_dir().to_path_buf())
}

pub fn get_data_dir() -> Option<PathBuf> {
    ProjectDirs::from("dev", "lunacat", "plonka").map(|x| x.data_dir().to_path_buf())
}

// #[cfg(test)]
// mod tests {
//     use super::*;

//     #[test]
//     fn it_works(
//     ) {}
// }
