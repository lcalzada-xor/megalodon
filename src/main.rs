use std::env;
use std::process::ExitCode;
use zada_xor::techniques::persistence::dinamic_com::dinamic_com;

#[allow(unused_imports)]
use zada_xor;

const BANNER: &str = include_str!("../banner.txt");

fn print_banner() {
    println!("{BANNER}");
    println!(
        "  {} v{} — COM Hijacking Persistence",
        env!("CARGO_PKG_NAME").to_uppercase(),
        env!("CARGO_PKG_VERSION")
    );
    println!("  https://github.com/lcalzada-xor");
    println!();
}

fn print_usage(bin: &str) {
    println!("Uso: {bin} [options]");
    println!();
    println!("Options:");
    println!("  -h, --help     Muestra esta ayuda");
    println!("  -v, --version  Muestra la versión");
    println!("  -p, --path     Ruta absoluta a la DLL (ej: C:\\ruta\\archivo.dll)");
}

fn validate_dll_path(dll_path: &str) -> Result<(), String> {
    let path = std::path::Path::new(dll_path);

    if !path.is_absolute() {
        return Err(
            "[!] El path de la dll debe ser una ruta absoluta (ej: C:\\ruta\\archivo.dll)."
                .to_string(),
        );
    }

    if dll_path.is_empty()
        || !path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("dll"))
        || dll_path
            .chars()
            .any(|c| c.is_control() || matches!(c, '<' | '>' | '"' | '|' | '?' | '*'))
        || !path.is_file()
    {
        return Err("[!] El path de la dll no es correcto.".to_string());
    }
    Ok(())
}

fn main() -> ExitCode {
    print_banner();

    let args: Vec<String> = env::args().collect();
    let bin = args.first().map(String::as_str).unwrap_or("megalodon");

    let dll_path: String;

    match args.get(1).map(String::as_str) {
        Some("-h" | "--help") => {
            print_usage(bin);
            return ExitCode::SUCCESS;
        }
        Some("-v" | "--version") => {
            println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Some("-p" | "--path") => {
            let Some(path) = args.get(2) else {
                eprintln!("Falta la ruta para -p/--path");
                print_usage(bin);
                return ExitCode::FAILURE;
            };
            dll_path = path.clone();
            if let Err(err) = validate_dll_path(&dll_path) {
                eprintln!("{err}");
                return ExitCode::FAILURE;
            }
            println!("Path: {dll_path}");
        }
        Some(other) => {
            eprintln!("Opción desconocida: {other}");
            print_usage(bin);
            return ExitCode::FAILURE;
        }
        None => {
            print_usage(bin);
            return ExitCode::SUCCESS;
        }
    }


    match dinamic_com(dll_path) {
        Ok(_) => {
            println!("[+] Claves en el registro creadas, candidato hijackeado!");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("[!] Error: {e}");
            ExitCode::FAILURE
        }
    }   

}
