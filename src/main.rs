use crate::dominio::urna::Urna;
use std::io::Write;
use std::process::ExitCode;
use std::{env, io};

pub mod dominio;

fn main() -> ExitCode {
    let parametros: Vec<String> = env::args().collect();

    if parametros.len() != 3 {
        println!("Quantidade errada de parâmetros. Execute assim:");
        println!("./urna_eletronica <arquivo_de_candidatos> <arquivo_de_relatorio>");
        return ExitCode::FAILURE;
    }

    let arquivo_candidatos = parametros
        .get(1)
        .expect("Está faltando o arquivo de candidatos");
    let arquivo_relatorio = parametros
        .get(2)
        .expect("Está faltando o arquivo de relatório");

    let mut urna = Urna::novo();

    if let Err(erro) = urna.carregar_candidatos_do_arquivo(arquivo_candidatos) {
        println!("Erro ao carregar os candidatos do arquivo: {erro:#?}");
        return ExitCode::FAILURE;
    }

    loop {
        println!(">> Em modo de VOTAÇÃO <<");
        urna.imprimir_candidatos_como_menu();
        print!("Digite o número do candidato: ");
        io::stdout().flush().unwrap();

        let mut entrada_teclado = String::new();
        io::stdin()
            .read_line(&mut entrada_teclado)
            .expect("Erro ao ler o número do candidato do teclado");
        println!();

        match entrada_teclado.trim() {
            "SAIR" => break,
            numero => urna.votar(numero),
        }
    }

    println!(">> Resultado da eleição <<");
    urna.encerrar();
    urna.imprimir_relatorio();

    if let Err(erro) = urna.salvar_relatorio_no_arquivo(arquivo_relatorio) {
        println!("Erro ao salvar o relatório no arquivo: {erro:#?}");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}
