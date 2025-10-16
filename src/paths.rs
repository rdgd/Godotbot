use std::env;

pub fn full_botfile_path () -> String {
    format!("{}/Botfile", env::current_dir().unwrap().display())
}

pub fn mk_addons_path() -> String {
    format!("{}/addons", env::current_dir().unwrap().display())
}

pub fn mk_cache_path() -> String {
    let home = env::var("HOME").expect("HOME environment variable not set");
    format!("{}/.bot/cache", home)
}

pub fn mk_config_path() -> String {
    let home = env::var("HOME").expect("HOME environment variable not set");
    format!("{}/.bot/config", home)
}
