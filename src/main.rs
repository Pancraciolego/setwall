use clap::Parser;

mod cmd;
mod app;

slint::include_modules!();

#[derive(Parser)]
#[command(name = "setwall", about = "A Wallpaper Setting Application")]
struct Args{
    #[arg(short,long)]
    favorite: Option<u8>,
}

fn main() -> Result<(), Box<dyn std::error::Error>>{
    
    let setwall_arguments = Args::parse();
    
    match setwall_arguments.favorite {
        Some(favorite) => {
            let _result = cmd::set_wallpaper(&cmd::get_favorite_path(favorite)?)?;
        }
        None => {
            let _error = app::start_app()?;
        }
    }

    Ok(())
}
