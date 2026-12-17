use crate::dominio::voto::Voto;

#[derive(Debug)]
pub struct Candidato {
    numero: String,
    nome: String,
    voto: Voto,
}

impl Candidato {
    pub fn novo(numero: &str, nome: &str) -> Self {
        Self {
            numero: numero.to_string(),
            nome: nome.to_string(),
            voto: Voto::default(),
        }
    }

    pub fn registrar_voto(&mut self) {
        self.voto.registrar_voto();
    }

    pub fn calcular_porcentagem(&mut self, votos_totais: usize) {
        self.voto.calcular_porcentagem(votos_totais);
    }

    pub fn formatar_para_relatorio(&self) -> String {
        format!("{}: {}", self.nome(), self.voto.formatar_para_relatorio())
    }

    pub fn numero(&self) -> &str {
        &self.numero
    }

    pub fn nome(&self) -> &str {
        &self.nome
    }
}

impl PartialEq<Candidato> for Candidato {
    fn eq(&self, other: &Candidato) -> bool {
        self.numero == other.numero
    }
}

impl PartialEq<str> for Candidato {
    fn eq(&self, other: &str) -> bool {
        self.numero == other
    }
}
