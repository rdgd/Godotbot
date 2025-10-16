use std::env;
use std::fs;
use flate2::read::GzDecoder;
use tar::Archive;
use std::path::{Path, PathBuf};
use std::io::{Write, self, Read};
use indicatif::{ProgressBar, ProgressStyle};

#[derive(Debug)]
enum Commands {
    Init,
    Install,
    Add,
    Clean,
    Help,
    Config,
    InstallCompletions
}

#[derive(Debug)]
enum CLIParseError {
    CommandNotFound,
    NoArgument
}

impl Commands {
    fn from_str(st: &str) -> Result<Self, CLIParseError> {
        match st {
            "init" => Ok(Commands::Init),
            "install" => Ok(Commands::Install),
            "add" => Ok(Commands::Add),
            "clean" => Ok(Commands::Clean),
            "config" => Ok(Commands::Config),
            "help" => Ok(Commands::Help),
            "install-completions" => Ok(Commands::InstallCompletions),
            _ => Err(CLIParseError::CommandNotFound)
        }
    }
}

fn help() {
  println!("\n📚 GODOBOT - Goes and does things for your Godot projects. Good little bot!\n");
  println!("USAGE:");
  println!("  bot <command> [options]\n");
  println!("COMMANDS:");
  println!("  init                    Create a new Botfile in the current directory");
  println!("  add <pkg> <ver>         Add a dependency (e.g., bot add author/project v1.0.0)");
  println!("  install                 Download and install all dependencies from Botfile");
  println!("  clean                   Clear the global package cache (~/.bot/cache)");
  println!("  config set <key> <val>  Set configuration (e.g., github-token)");
  println!("  config get <key>        Get configuration value");
  println!("  install-completions     Install man page and shell completions\n");
  println!("EXAMPLES:");
  println!("  bot init");
  println!("  bot add dialogic-godot/dialogic v2.0");
  println!("  bot install");
  println!("  bot config set github-token ghp_xxxxxxxxxxxx");
  println!("  bot config get github-token");
  println!("  GITHUB_TOKEN=ghp_xxx bot install  # Use env var instead");
  println!("  sudo bot install-completions      # Install man page");
  println!("  bot clean\n");
}

fn print_banner() {
    println!(r#"
 ________  ________  ________  ________  ________  ________  _________   
|\   ____\|\   __  \|\   ___ \|\   __  \|\   __  \|\   __  \|\___   ___\ 
\ \  \___|\ \  \|\  \ \  \_|\ \ \  \|\  \ \  \|\ /\ \  \|\  \|___ \  \_| 
 \ \  \  __\ \  \\\  \ \  \ \\ \ \  \\\  \ \   __  \ \  \\\  \   \ \  \  
  \ \  \|\  \ \  \\\  \ \  \_\\ \ \  \\\  \ \  \|\  \ \  \\\  \   \ \  \ 
   \ \_______\ \_______\ \_______\ \_______\ \_______\ \_______\   \ \__\
    \|_______|\|_______|\|_______|\|_______|\|_______|\|_______|    \|__|
                                                                                                                     "#);
}

fn parse_args <T: Iterator>(_a: T) -> std::result::Result<Vec<String>, CLIParseError> {
    let args: Vec<String> = env::args().collect();
    if args.len() == 1 {
        return Err(CLIParseError::NoArgument);
    }

    Ok(args)
}

fn full_botfile_path () -> String {
    format!("{}/Botfile", env::current_dir().unwrap().display())
}


fn init() {
   let f = fs::exists(full_botfile_path()).unwrap();
   if f {
       println!("Botfile detected. Nothing to do... goodbye!");
   } else {
       println!("Creating Botfile");
       let content = "[package]\nname = \"my-project\"\nversion = \"0.1.0\"\n\n[deps]";
       let mut file = fs::File::create("Botfile")
           .expect("Something went wrong creating the Botfile");
       file.write_all(content.as_bytes()).expect("Created but couldn't write to the Botfile. It is likely empty or corrupted.")
   }
}

#[derive(Debug, Clone)]
struct Package {
    author: String,
    name: String,
    version: String
}

impl Package {
    fn from_str (s: &str) -> Self {
        let (author, rest) = s.trim().split_once("/").unwrap();
        let (name, rest) = rest.trim().split_once("=").unwrap();
        let version = rest.trim();

        Self {
            author: author.trim().to_string(),
            name: name.trim().to_string(),
            version: version.trim()[1..version.len() - 1].to_string()
        }
    }

    fn mk_url (&self) -> String {
        format!("https://github.com/{0}/{1}/archive/refs/tags/{2}.tar.gz", self.author, self.name, self.version)
    }

    fn mk_filename (&self) -> String {
        format!("{}/{}-{}-{}.tar.gz", mk_cache_path(), self.author, self.name, self.version)
    }

    fn mk_dirname (&self) -> String {
        format!("{}/{}/", mk_addons_path(), self.name)
    }

    fn download(&self) -> io::Result<()> {
        let filename = self.mk_filename();

        // Check if already in cache
        if Path::new(&filename).exists() {
            println!("✓ Cache hit - {}-{}-{}", self.author, self.name, self.version);
            return Ok(());
        }

        println!("⬇ Downloading {}/{} {}...", self.author, self.name, self.version);

        // Build request with optional authentication
        let client = reqwest::blocking::Client::new();
        let mut request = client.get(self.mk_url());

        // Add GitHub token if available
        if let Some(token) = get_github_token() {
            request = request.header("Authorization", format!("Bearer {}", token));
        }

        let response_result = request.send();

        let response = match response_result {
            Ok(r) => r,
            Err(e) => {
                eprintln!("✗ Network error: {}", e);
                return Err(io::Error::new(io::ErrorKind::Other, "Failed to download"));
            }
        };

        let mut response = match response.error_for_status() {
            Ok(r) => r,
            Err(e) => {
                eprintln!("✗ HTTP error: {}", e);
                eprintln!("  URL: {}", self.mk_url());
                eprintln!("  This usually means the tag doesn't exist or the repo is private");
                return Err(io::Error::new(io::ErrorKind::NotFound, "Package not found"));
            }
        };

        // Get content length for progress bar
        let total_size = response.content_length().unwrap_or(0);

        // Create progress bar
        let pb = ProgressBar::new(total_size);
        pb.set_style(
            ProgressStyle::default_bar()
                .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta})")
                .unwrap()
                .progress_chars("#>-")
        );

        // Download with progress
        let mut file = fs::File::create(&filename)?;
        let mut downloaded: u64 = 0;
        let mut buffer = [0; 8192]; // 8KB buffer

        loop {
            let bytes_read = response.read(&mut buffer)?;
            if bytes_read == 0 {
                break;
            }
            file.write_all(&buffer[..bytes_read])?;
            downloaded += bytes_read as u64;
            pb.set_position(downloaded);
        }

        pb.finish_with_message("✓ Downloaded to cache");
        Ok(())
    }

    fn extract(&self) -> io::Result<()> {
        let file = fs::File::open(self.mk_filename())?;
        let tar_gz = GzDecoder::new(file);
        let mut archive = Archive::new(tar_gz);

        let dest = PathBuf::from(self.mk_dirname());

        for entry_result in archive.entries()? {
            let mut entry = entry_result?;
            let entry_path = entry.path()?;

            // Strip the first component (the root directory from GitHub's archive)
            let stripped_path = entry_path.components().skip(1).collect::<PathBuf>();
            let full_path = dest.join(stripped_path);
            entry.unpack(&full_path)?;
        }

        // Keep the tar.gz in cache for future use
        Ok(())
    }
}

fn mk_addons_path() -> String {
    format!("{}/addons", env::current_dir().unwrap().display())
}

fn mk_cache_path() -> String {
    let home = env::var("HOME").expect("HOME environment variable not set");
    format!("{}/.bot/cache", home)
}

fn mk_config_path() -> String {
    let home = env::var("HOME").expect("HOME environment variable not set");
    format!("{}/.bot/config", home)
}

fn read_config() -> std::collections::HashMap<String, String> {
    let config_path = mk_config_path();

    if !Path::new(&config_path).exists() {
        return std::collections::HashMap::new();
    }

    let content = match fs::read_to_string(&config_path) {
        Ok(c) => c,
        Err(_) => return std::collections::HashMap::new(),
    };

    let mut config = std::collections::HashMap::new();
    for line in content.lines() {
        if let Some((key, value)) = line.split_once('=') {
            config.insert(key.trim().to_string(), value.trim().to_string());
        }
    }
    config
}

fn write_config(config: &std::collections::HashMap<String, String>) -> io::Result<()> {
    let config_path = mk_config_path();
    let bot_dir = Path::new(&config_path).parent().unwrap();

    // Ensure .bot directory exists
    if !bot_dir.exists() {
        fs::create_dir_all(bot_dir)?;
    }

    let mut content = String::new();
    for (key, value) in config {
        content.push_str(&format!("{}={}\n", key, value));
    }

    fs::write(&config_path, content)?;
    Ok(())
}

fn get_github_token() -> Option<String> {
    // First check environment variable
    if let Ok(token) = env::var("GITHUB_TOKEN") {
        return Some(token);
    }

    // Then check config file
    let config = read_config();
    config.get("github-token").cloned()
}

fn install() {
  let botfile_path = full_botfile_path();

  if !Path::new(&botfile_path).exists() {
      eprintln!("✗ Error: Botfile not found in current directory");
      eprintln!("  Run 'bot init' to create one");
      return;
  }

  let conf = match fs::read_to_string(&botfile_path) {
      Ok(c) => c,
      Err(e) => {
          eprintln!("✗ Error reading Botfile: {}", e);
          return;
      }
  };

  let lines = conf.lines();
  let mut in_section = false;
  let mut packages = vec![];
  for line in lines {
      let l = line.trim();
      if l == "[deps]" {
          in_section = true;
          continue;
      } else if !in_section {
          continue;
      } else if l.starts_with("[") {
          break;
      } else {
          packages.push(Package::from_str(l));
      }
  }
  // Ensure cache directory exists
  let cache_path_str = mk_cache_path();
  let cache_path = Path::new(&cache_path_str);
  if !cache_path.exists() {
      println!("Creating cache directory at {}...", cache_path.display());
      fs::create_dir_all(cache_path).expect("Failed to create cache directory");
  }

  //check for addons dir, create if not exists
  let addons_path_str = format!("{}/addons", env::current_dir().unwrap().display());
  let addons_path = Path::new(&addons_path_str);
  if addons_path.exists() {
      if addons_path.is_file() {
          panic!("Can't unpack dependencies because you have a file named addons in the root of your project. addons should be a directory!");
      }
  } else {
      println!("addons dir does not exist. creating...");
      let _ = fs::create_dir(addons_path);
      println!("addons dir created");
  }

  for package in &packages {
      if let Err(e) = package.download() {
          eprintln!("✗ Failed to download {}/{}: {}", package.author, package.name, e);
          eprintln!("  Skipping this package...");
          continue;
      }

      if let Err(e) = package.extract() {
          eprintln!("✗ Failed to extract {}/{}: {}", package.author, package.name, e);
          eprintln!("  Skipping this package...");
          continue;
      }

      println!("✓ Installed {}/{} {}", package.author, package.name, package.version);
  }

  println!("\n✓ Installation complete!");
}

fn add() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 4 {
        eprintln!("✗ Error: 'add' command requires two arguments: <author/project> <version>");
        eprintln!("  Usage: bot add author/project v1.0.0");
        return;
    }

    let package_spec = &args[2];
    let version = &args[3];

    // Validate package spec format (should contain /)
    if !package_spec.contains('/') {
        eprintln!("✗ Error: Package must be in format 'author/project'");
        return;
    }

    // Check if Botfile exists
    let botfile_path = full_botfile_path();
    if !Path::new(&botfile_path).exists() {
        eprintln!("✗ Error: Botfile not found. Run 'bot init' first.");
        return;
    }

    // Read existing Botfile
    let content = fs::read_to_string(&botfile_path)
        .expect("Failed to read Botfile");

    // Check if dependency already exists
    let dep_line = format!("{} = \"{}\"", package_spec, version);
    if content.contains(package_spec) {
        eprintln!("⚠ Warning: {} is already in Botfile. Updating version...", package_spec);

        // Remove old line and add new one
        let lines: Vec<&str> = content.lines().collect();
        let mut new_content = String::new();
        let mut in_deps = false;

        for line in lines {
            let trimmed = line.trim();
            if trimmed == "[deps]" {
                in_deps = true;
                new_content.push_str(line);
                new_content.push('\n');
            } else if in_deps && trimmed.starts_with(package_spec) {
                // Replace this line with updated version
                new_content.push_str(&dep_line);
                new_content.push('\n');
            } else {
                new_content.push_str(line);
                new_content.push('\n');
            }
        }

        fs::write(&botfile_path, new_content)
            .expect("Failed to write to Botfile");
        println!("✓ Updated {} to {}", package_spec, version);
    } else {
        // Append to [deps] section
        let mut new_content = content.clone();
        if !new_content.ends_with('\n') {
            new_content.push('\n');
        }
        new_content.push_str(&dep_line);
        new_content.push('\n');

        fs::write(&botfile_path, new_content)
            .expect("Failed to write to Botfile");
        println!("✓ Added {} {} to Botfile", package_spec, version);
    }
}

fn clean() {
    let cache_path_str = mk_cache_path();
    let cache_path = Path::new(&cache_path_str);

    if !cache_path.exists() {
        println!("Cache directory doesn't exist. Nothing to clean!");
        return;
    }

    println!("Cleaning cache at {}...", cache_path.display());

    match fs::remove_dir_all(cache_path) {
        Ok(_) => println!("✓ Cache cleared successfully!"),
        Err(e) => eprintln!("✗ Failed to clear cache: {}", e),
    }
}

fn install_completions() {
    // Embedded man page content
    const MAN_PAGE: &str = include_str!("../bot.1");

    let man_dir = "/usr/local/share/man/man1";
    let man_path = format!("{}/bot.1", man_dir);

    println!("Installing man page...");

    // Check if we have write permissions
    if !Path::new(man_dir).exists() {
        match fs::create_dir_all(man_dir) {
            Ok(_) => {},
            Err(e) => {
                eprintln!("✗ Error: Cannot create directory {}", man_dir);
                eprintln!("  {}", e);
                eprintln!("  Try running with sudo: sudo bot install-completions");
                return;
            }
        }
    }

    // Write man page
    match fs::write(&man_path, MAN_PAGE) {
        Ok(_) => {
            println!("✓ Man page installed to {}", man_path);

            // Update man database
            println!("Updating man database...");
            let output = std::process::Command::new("mandb")
                .output();

            match output {
                Ok(result) => {
                    if result.status.success() {
                        println!("✓ Man database updated");
                    } else {
                        println!("⚠ Warning: mandb command failed (this is usually okay)");
                    }
                }
                Err(_) => {
                    println!("⚠ Warning: Could not run mandb (this is usually okay)");
                }
            }

            println!("\n✓ Installation complete!");
            println!("  Try: man bot");
        }
        Err(e) => {
            eprintln!("✗ Error: Cannot write to {}", man_path);
            eprintln!("  {}", e);
            eprintln!("  Try running with sudo: sudo bot install-completions");
        }
    }
}

fn config() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        eprintln!("✗ Error: 'config' command requires a subcommand");
        eprintln!("  Usage: bot config set <key> <value>");
        return;
    }

    let subcommand = &args[2];

    match subcommand.as_str() {
        "set" => {
            if args.len() < 5 {
                eprintln!("✗ Error: 'config set' requires key and value");
                eprintln!("  Usage: bot config set github-token ghp_xxxxxxxxxxxx");
                return;
            }

            let key = &args[3];
            let value = &args[4];

            let mut cfg = read_config();
            cfg.insert(key.to_string(), value.to_string());

            match write_config(&cfg) {
                Ok(_) => {
                    if key == "github-token" {
                        println!("✓ GitHub token configured");
                        println!("  You can now install from private repositories");
                    } else {
                        println!("✓ Set {} = {}", key, value);
                    }
                }
                Err(e) => {
                    eprintln!("✗ Failed to write config: {}", e);
                }
            }
        }
        "get" => {
            if args.len() < 4 {
                eprintln!("✗ Error: 'config get' requires a key");
                eprintln!("  Usage: bot config get github-token");
                return;
            }

            let key = &args[3];
            let cfg = read_config();

            if let Some(value) = cfg.get(key) {
                // Mask sensitive values
                if key == "github-token" {
                    let masked = if value.len() > 8 {
                        format!("{}...{}", &value[..4], &value[value.len()-4..])
                    } else {
                        "***".to_string()
                    };
                    println!("{} = {}", key, masked);
                } else {
                    println!("{} = {}", key, value);
                }
            } else {
                println!("{} is not set", key);
            }
        }
        _ => {
            eprintln!("✗ Error: Unknown config subcommand '{}'", subcommand);
            eprintln!("  Available: set, get");
        }
    }
}
fn main() {
    print_banner();

    let args = parse_args(env::args())
        .unwrap_or_else(|err| {
            match err {
                CLIParseError::NoArgument => {
                    eprintln!("✗ Error: No command provided\n");
                    help();
                    std::process::exit(1);
                }
                CLIParseError::CommandNotFound => {
                    eprintln!("✗ Error: Unknown command\n");
                    help();
                    std::process::exit(1);
                }
            }
        });

    let command = Commands::from_str(&args[1])
        .unwrap_or_else(|_err| {
            eprintln!("✗ Error: Unknown command '{}'\n", &args[1]);
            help();
            std::process::exit(1);
        });

    match command {
        Commands::Init => init(),
        Commands::Install => install(),
        Commands::Add => add(),
        Commands::Clean => clean(),
        Commands::Config => config(),
        Commands::Help => help(),
        Commands::InstallCompletions => install_completions()
    }
}
