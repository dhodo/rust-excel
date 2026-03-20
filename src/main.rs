use json_to_xlsx::{generate_xlsx_from_file, generate_xlsx_from_str};
use std::env;
use std::io::{self, Read};
use std::process;

fn print_help(program: &str) {
    eprintln!(
        "\
Uso:
  {0} --json '<json>' --output salida.xlsx
  {0} --input datos.json --output salida.xlsx
  {0} --stdin --output salida.xlsx
  echo '{{...}}' | {0} --output salida.xlsx
",
        program
    );
}

fn read_stdin() -> Result<String, String> {
    let mut buffer = String::new();
    io::stdin()
        .read_to_string(&mut buffer)
        .map_err(|e| format!("No se pudo leer stdin: {e}"))?;

    if buffer.trim().is_empty() {
        return Err("stdin está vacío".to_string());
    }

    Ok(buffer)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let program = args
        .first()
        .cloned()
        .unwrap_or_else(|| "json_to_xlsx_cli".to_string());

    let mut json_inline: Option<String> = None;
    let mut input_file: Option<String> = None;
    let mut output_file: Option<String> = None;
    let mut use_stdin = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("Falta el valor para --json");
                    print_help(&program);
                    process::exit(1);
                }
                json_inline = Some(args[i].clone());
            }
            "--input" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("Falta el valor para --input");
                    print_help(&program);
                    process::exit(1);
                }
                input_file = Some(args[i].clone());
            }
            "--output" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("Falta el valor para --output");
                    print_help(&program);
                    process::exit(1);
                }
                output_file = Some(args[i].clone());
            }
            "--stdin" => {
                use_stdin = true;
            }
            "--help" | "-h" => {
                print_help(&program);
                process::exit(0);
            }
            other => {
                eprintln!("Argumento no reconocido: {other}");
                print_help(&program);
                process::exit(1);
            }
        }
        i += 1;
    }

    let output = match output_file {
        Some(v) => v,
        None => {
            eprintln!("Debes indicar --output");
            print_help(&program);
            process::exit(1);
        }
    };

    let sources = [
        json_inline.is_some(),
        input_file.is_some(),
        use_stdin,
    ]
    .into_iter()
    .filter(|v| *v)
    .count();

    if sources > 1 {
        eprintln!("Usa solo una fuente de entrada: --json, --input o --stdin");
        process::exit(1);
    }

    let result = if let Some(json) = json_inline {
        generate_xlsx_from_str(&json, &output)
    } else if let Some(file) = input_file {
        generate_xlsx_from_file(file, &output)
    } else {
        match read_stdin() {
            Ok(json) => generate_xlsx_from_str(&json, &output),
            Err(err) => Err(err),
        }
    };

    match result {
        Ok(()) => {
            println!(r#"{{"ok":true,"output":"{}"}}"#, output);
        }
        Err(err) => {
            eprintln!("ERROR: {}", err);
            process::exit(1);
        }
    }
}