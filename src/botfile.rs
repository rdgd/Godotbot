use std::fs;
use std::env;
use std::io::Write;
use std::path::Path;
use crate::paths;
use crate::package::Package;

pub fn init() {
   let f = fs::exists(paths::full_botfile_path()).unwrap();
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

pub fn add() {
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
    let botfile_path = paths::full_botfile_path();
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

pub fn install() {
  let botfile_path = paths::full_botfile_path();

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
  let cache_path_str = paths::mk_cache_path();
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
