
use std::io::{BufRead, BufReader,};
use std::{fs, io};
use std::fs::OpenOptions;
use std::path::PathBuf;
use std::process::Command;

fn get_working_path() -> io::Result<PathBuf>{
    let mut path = dirs::home_dir().ok_or_else(||{
        io::Error::new(io::ErrorKind::NotFound, "Could not find home directory")
    })?;
    path.push(".local");
    path.push("setwall");
    fs::create_dir_all(&path)?;
    Ok(path)
}

pub fn get_favorite_path(fav: u8) -> io::Result<String>{
    let mut path = get_working_path()?;
    
    path.push("favorites.txt");

    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(&path)?;

    let reader = BufReader::new(file);

    let line = reader
        .lines()
        .nth(fav.into())
        .transpose()?
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "No Favorites There!"))?;
    
    Ok(line)
        

}

pub fn set_wallpaper(string: &str) -> Result<(), std::io::Error>{
    let mut working_path = get_working_path()?;
    working_path.push(string);
    let working_path = working_path.to_string_lossy().into_owned();
    let _child = Command::new("swaybg")
        .args(["-m","fill","-i", &working_path])
        .spawn()?;

    println!("Success");
    Ok(())
}