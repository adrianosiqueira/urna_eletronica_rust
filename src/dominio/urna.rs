use crate::dominio::candidato::Candidato;
use crate::dominio::voto::Voto;
use std::fs::OpenOptions;
use std::io;
use std::io::{BufRead, BufReader, BufWriter, Write};

#[derive(Debug, Default)]
pub struct Urna {
    candidatos: Vec<Candidato>,
    votos_brancos: Voto,
    votos_nulos: Voto,
    votos_totais: usize,
}

impl Urna {
    pub fn novo() -> Self {
        Urna::default()
    }

    pub fn carregar_candidatos_do_arquivo(&mut self, caminho: &str) -> Result<(), io::Error> {
        let arquivo = OpenOptions::new().read(true).open(caminho)?;
        let leitor = BufReader::new(arquivo);

        for linha in leitor.lines() {
            let linha = linha?;
            let mut dados = linha.split("::");

            let (Some(numero), Some(nome)) = (dados.next(), dados.next()) else {
                println!("Linha corrompida: \"{linha}\"");
                continue;
            };

            let candidato = Candidato::novo(numero, nome);
            self.candidatos.push(candidato);
        }

        Ok(())
    }

    pub fn salvar_relatorio_no_arquivo(&self, caminho: &str) -> Result<(), io::Error> {
        let arquivo = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(caminho)?;

        let mut escritor = BufWriter::new(arquivo);
        let _ = writeln!(escritor, "{self:#?}");
        escritor.flush()
    }

    pub fn votar(&mut self, numero: &str) {
        self.votos_totais += 1;

        if numero.is_empty() {
            self.votos_brancos.registrar_voto();
            return;
        }

        for candidato in &mut self.candidatos {
            if candidato == numero {
                candidato.registrar_voto();
                return;
            }
        }

        self.votos_nulos.registrar_voto();
    }

    pub fn encerrar(&mut self) {
        self.votos_brancos.calcular_porcentagem(self.votos_totais);
        self.votos_nulos.calcular_porcentagem(self.votos_totais);

        for candidato in &mut self.candidatos {
            candidato.calcular_porcentagem(self.votos_totais);
        }
    }

    pub fn imprimir_relatorio(&self) {
        for candidato in &self.candidatos {
            println!("{}", candidato.formatar_para_relatorio());
        }

        println!();
        println!(
            "Votos brancos: {}",
            self.votos_brancos.formatar_para_relatorio()
        );
        println!(
            "Votos nulos: {}",
            self.votos_nulos.formatar_para_relatorio()
        );
        println!();
        println!("Total de votos: {}", self.votos_totais);
    }

    pub fn imprimir_candidatos_como_menu(&self) {
        for candidato in &self.candidatos {
            println!("{} - {}", candidato.numero(), candidato.nome());
        }
    }
}
