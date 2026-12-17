#[derive(Debug, Default)]
pub struct Voto {
    quantidade: usize,
    porcentagem: f64,
}

impl Voto {
    pub fn registrar_voto(&mut self) {
        self.quantidade += 1;
    }

    pub fn calcular_porcentagem(&mut self, votos_totais: usize) {
        if votos_totais == 0 {
            self.porcentagem = 0.0;
            return;
        }

        self.porcentagem = 100.0 * self.quantidade as f64 / votos_totais as f64;
    }

    pub fn formatar_para_relatorio(&self) -> String {
        format!("{} ({:.2}%)", self.quantidade(), self.porcentagem())
    }

    pub fn quantidade(&self) -> usize {
        self.quantidade
    }

    pub fn porcentagem(&self) -> f64 {
        self.porcentagem
    }
}
