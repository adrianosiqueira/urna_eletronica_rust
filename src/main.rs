use crate::dominio::urna::Urna;

pub mod dominio;

fn main() {
    let arquivo_candidatos = "/home/adriano/urna.candidatos.txt";
    let arquivo_relatorio = "/home/adriano/urna.relatorio.txt";

    let mut urna = Urna::novo();

    if let Err(erro) = urna.carregar_candidatos_do_arquivo(arquivo_candidatos) {
        println!("Erro ao carregar os candidatos do arquivo: {erro:#?}");
        return;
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
        return;
    }
}
