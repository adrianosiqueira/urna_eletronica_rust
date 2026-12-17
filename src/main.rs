use crate::dominio::urna::Urna;
use std::env;
use std::process::ExitCode;

pub mod dominio;

fn main() -> ExitCode {
    let parametros: Vec<String> = env::args().collect();

    if parametros.len() != 3 {
        println!("Quantidade errada de parâmetros. Execute assim:");
        println!("./urna_eletronica_rust -- <arquivo_de_candidatos> <arquivo_de_relatorio>");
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

    urna.votar("");
    urna.votar("00");
    urna.votar("11");
    urna.votar("11");
    urna.votar("11");
    urna.votar("11");
    urna.votar("22");

    urna.encerrar();
    urna.imprimir_relatorio();

    if let Err(erro) = urna.salvar_relatorio_no_arquivo(arquivo_relatorio) {
        println!("Erro ao salvar o relatório no arquivo: {erro:#?}");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}
