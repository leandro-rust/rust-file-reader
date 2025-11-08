use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};



fn main() {

  

    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("Uso: cargo run -- <arquivo1>")
    }

    for caminho in &args[1..] {
        println!("Tentando abrir arquivo {}", caminho);

        match File::open(caminho) {
            Ok(file) => {
                let reader = BufReader::new(file);
                for line in reader.lines() {
                    match line {
                        Ok(content) => println!("{}", content),
                        Err(e) => println!("Erro ao ler linha: {}", e),
                    }
                }
            }
            Err(e) => {
                println!("Erro ao abrir {}: {}", caminho, e);
            }
    }    
}
}
   



    
    