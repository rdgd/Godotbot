use std::env;
use std::fs;
use flate2::read::GzDecoder;
use tar::{Archive, Entry};
use std::path::{Path, PathBuf};
use std::io::{Write, self, BufReader, Read, copy};

#[derive(Debug)]
enum Commands {
    Init,
    Install,
    Add
}

#[derive(Debug)]
enum CLIParseError {
    CommandNotFound,
    NoArgument
}

impl Commands {
    fn from_str(s: &str) -> Result<Self, CLIParseError> {
        match s {
            "init" => Ok(Commands::Init),
            "install" => Ok(Commands::Install),
            "add" => Ok(Commands::Add),
            _ => Err(CLIParseError::CommandNotFound)
        }
    }
}

fn help() -> String {
  "You must pass an argument".to_string()
}

fn print_banner() {
    println!(r#"
 ________  ________  _________   
|\   __  \|\   __  \|\___   ___\ 
\ \  \|\ /\ \  \|\  \|___ \  \_| 
 \ \   __  \ \  \\\  \   \ \  \  
  \ \  \|\  \ \  \\\  \   \ \  \ 
   \ \_______\ \_______\   \ \__\
    \|_______|\|_______|    \|__|

                                            "#);
}

fn parse_args <T: Iterator>(a: T) -> std::result::Result<Vec<String>, CLIParseError> {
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
       println!("Botfile detected. nothing to do. goodbye!");
   } else {
       println!("NOT DETECTED. need to create the Botfile");
       let content = "[package]\nname = \"my-project\"\nversion = \"0.1.0\"\n\n[deps]";
       let mut file = fs::File::create("Botfile")
           .expect("Something went wrong creating the Botfile");
       file.write_all(content.as_bytes()).expect("couldn't write to the created file")
   }
}

#[derive(Debug)]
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
        let foo = format!("https://github.com/{0}/{1}/archive/refs/tags/{2}.tar.gz", self.author, self.name, self.version);
        println!("{foo}");
        foo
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
            println!("Found {}-{}-{} in cache, skipping download", self.author, self.name, self.version);
            return Ok(());
        }

        println!("Downloading {}/{} {}...", self.author, self.name, self.version);
        let mut response = reqwest::blocking::get(self.mk_url())
            .unwrap()
            .error_for_status()
            .unwrap();
        let mut file = fs::File::create(&filename)?;
        copy(&mut response, &mut file)?;
        println!("Downloaded to cache");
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

fn install() {
  let conf = fs::read_to_string(full_botfile_path()).unwrap();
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
      } else {
          println!("addons dir already exists");
      }
  } else {
      println!("addons dir does not exist. creating...");
      fs::create_dir(addons_path);
      println!("addons dir created");
  }

  for package in &packages {
      package.download().expect("Failed to download package");
      package.extract().expect("Failed to extract package");
  }

  println!("{:?}", &packages);
}

fn add() {}
fn main() {
    print_banner();

    let args = parse_args(env::args())
        .unwrap_or_else(|err| {
            panic!("{:?} \n\r {}", err, help());
        });

    let command = Commands::from_str(&args[1])
        .unwrap_or_else(|err| {
            panic!("{:?} \n\r {}", err, help()); 
        });
    
    match command {
        Commands::Init => init(),
        Commands::Install => install(),
        Commands::Add => add(),
    }
    println!("Hello, world! {:?}", command);
}
