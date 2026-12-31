//! Recorte do histórico por semanas, meses ou anos.
//!
//! O período conta para trás a partir da data do concurso mais recente, e não
//! de hoje. Entram os concursos com data POSTERIOR ao limite: 7 × N dias antes
//! para semanas, ou o mesmo dia N meses (ou anos) antes. Se o mês de chegada
//! não tiver esse dia, o limite é o último dia dele (31/03 menos 1 mês é o
//! fim de fevereiro).

use crate::historico::Sorteio;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unidade {
    Semanas,
    Meses,
    Anos,
}

/// A ordem dos campos faz a comparação seguir o calendário.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Data {
    ano: i64,
    mes: i64,
    dia: i64,
}

impl Data {
    /// Lê uma data no formato dd/mm/aaaa.
    pub fn ler(texto: &str) -> Option<Self> {
        let mut partes = texto.split('/').map(str::parse::<i64>);
        let dia = partes.next()?.ok()?;
        let mes = partes.next()?.ok()?;
        let ano = partes.next()?.ok()?;
        let valida = partes.next().is_none()
            && (1..=12).contains(&mes)
            && (1..=dias_no_mes(ano, mes)).contains(&dia);
        valida.then_some(Self { ano, mes, dia })
    }

    /// Dias corridos desde uma origem fixa, para contar intervalos.
    fn em_dias(self) -> i64 {
        // O ano começa em março, para o dia extra do bissexto ficar no fim.
        let ano = if self.mes <= 2 { self.ano - 1 } else { self.ano };
        let mes = (self.mes + 9) % 12;
        ano * 365 + ano.div_euclid(4) - ano.div_euclid(100)
            + ano.div_euclid(400)
            + (mes * 153 + 2) / 5
            + self.dia
    }

    /// O mesmo dia `meses` antes, ou o último dia do mês se ele não existir.
    fn menos_meses(self, meses: i64) -> Self {
        let total = (self.ano * 12 + self.mes - 1).saturating_sub(meses);
        let (ano, mes) = (total.div_euclid(12), total.rem_euclid(12) + 1);
        let dia = self.dia.min(dias_no_mes(ano, mes));
        Self { ano, mes, dia }
    }

    /// Se esta data cai nas `quantidade` unidades que terminam em `fim`.
    fn dentro(self, fim: Self, unidade: Unidade, quantidade: u64) -> bool {
        // Teto muito acima de qualquer histórico, só para a conta não estourar.
        let n = quantidade.min(1_000_000) as i64;
        match unidade {
            Unidade::Semanas => self.em_dias() > fim.em_dias() - 7 * n,
            Unidade::Meses => self > fim.menos_meses(n),
            Unidade::Anos => self > fim.menos_meses(12 * n),
        }
    }
}

fn dias_no_mes(ano: i64, mes: i64) -> i64 {
    match mes {
        2 if ano % 4 == 0 && (ano % 100 != 0 || ano % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn data(sorteio: &Sorteio) -> Data {
    Data::ler(&sorteio.data).unwrap_or_else(|| panic!("data inválida: {}", sorteio.data))
}

/// Quantos concursos entram no período.
///
/// `sorteios` vai do mais recente para o mais antigo.
pub fn concursos_no_periodo(sorteios: &[Sorteio], unidade: Unidade, quantidade: u64) -> usize {
    let Some(ultimo) = sorteios.first() else {
        return 0;
    };
    let fim = data(ultimo);
    sorteios
        .iter()
        .take_while(|s| data(s).dentro(fim, unidade, quantidade))
        .count()
}

/// A menor quantidade que certamente abrange o histórico inteiro.
pub fn quantidade_maxima(sorteios: &[Sorteio], unidade: Unidade) -> u64 {
    let (Some(ultimo), Some(primeiro)) = (sorteios.first(), sorteios.last()) else {
        return 1;
    };
    let (fim, inicio) = (data(ultimo), data(primeiro));
    let maximo = match unidade {
        Unidade::Semanas => (fim.em_dias() - inicio.em_dias()) / 7 + 1,
        Unidade::Meses => (fim.ano - inicio.ano) * 12 + fim.mes - inicio.mes + 1,
        Unidade::Anos => fim.ano - inicio.ano + 1,
    };
    maximo.max(1) as u64
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::historico::{carregar, Faixa};

    fn d(texto: &str) -> Data {
        Data::ler(texto).unwrap()
    }

    /// Histórico de mentira, do mais recente para o mais antigo.
    fn historico(datas: &[&'static str]) -> Vec<Sorteio> {
        let faixa = Faixa { ganhadores: 0, premio_centavos: 0 };
        datas
            .iter()
            .map(|&data| Sorteio {
                concurso: 1,
                data: data.to_string(),
                dezenas: [1, 2, 3, 4, 5, 6],
                sena: faixa,
                quina: faixa,
                quadra: faixa,
                cidades: String::new(),
            })
            .collect()
    }

    #[test]
    fn le_datas_e_recusa_as_invalidas() {
        assert_eq!(d("29/02/2024"), Data { ano: 2024, mes: 2, dia: 29 });
        for ruim in ["29/02/2025", "31/04/2025", "00/01/2025", "01/13/2025", "1/2", "a", "1/1/1/1"] {
            assert_eq!(Data::ler(ruim), None, "{ruim}");
        }
    }

    #[test]
    fn conta_os_dias_entre_datas() {
        let entre = |a, b| d(b).em_dias() - d(a).em_dias();
        assert_eq!(entre("28/02/2024", "01/03/2024"), 2);
        assert_eq!(entre("28/02/2025", "01/03/2025"), 1);
        assert_eq!(entre("28/02/1900", "01/03/1900"), 1);
        assert_eq!(entre("28/02/2000", "01/03/2000"), 2);
        assert_eq!(entre("31/12/2025", "01/01/2026"), 1);
        assert_eq!(entre("01/01/2024", "01/01/2025"), 366);
    }

    #[test]
    fn volta_meses_respeitando_o_fim_do_mes() {
        assert_eq!(d("31/03/2025").menos_meses(1), d("28/02/2025"));
        assert_eq!(d("31/03/2024").menos_meses(1), d("29/02/2024"));
        assert_eq!(d("31/05/2025").menos_meses(1), d("30/04/2025"));
        assert_eq!(d("29/02/2024").menos_meses(12), d("28/02/2023"));
        assert_eq!(d("29/02/2024").menos_meses(48), d("29/02/2020"));
        assert_eq!(d("15/01/2026").menos_meses(1), d("15/12/2025"));
        assert_eq!(d("15/01/2026").menos_meses(13), d("15/12/2024"));
    }

    #[test]
    fn o_limite_fica_de_fora() {
        let h = historico(&["31/03/2025", "01/03/2025", "28/02/2025"]);
        assert_eq!(concursos_no_periodo(&h, Unidade::Meses, 1), 2);

        // Uma semana antes de 05/01/2026 é 29/12/2025, que já não entra.
        let h = historico(&["05/01/2026", "30/12/2025", "29/12/2025"]);
        assert_eq!(concursos_no_periodo(&h, Unidade::Semanas, 1), 2);
        assert_eq!(concursos_no_periodo(&h, Unidade::Semanas, 2), 3);

        let h = historico(&["29/02/2024", "01/03/2023", "28/02/2023"]);
        assert_eq!(concursos_no_periodo(&h, Unidade::Anos, 1), 2);
        assert_eq!(concursos_no_periodo(&h, Unidade::Anos, 2), 3);
    }

    #[test]
    fn quantidade_maxima_cobre_o_historico_e_exagero_nao_quebra() {
        let todos = carregar();
        // O corte para no primeiro concurso antigo, então as datas precisam estar em ordem.
        assert!(todos.windows(2).all(|s| data(&s[0]) >= data(&s[1])));
        for unidade in [Unidade::Semanas, Unidade::Meses, Unidade::Anos] {
            let maximo = quantidade_maxima(&todos, unidade);
            assert_eq!(concursos_no_periodo(&todos, unidade, maximo), todos.len());
            assert_eq!(concursos_no_periodo(&todos, unidade, u64::MAX), todos.len());
            assert!(concursos_no_periodo(&todos, unidade, 1) >= 1);
            assert!(concursos_no_periodo(&todos, unidade, 1) < todos.len());
            assert_eq!(concursos_no_periodo(&[], unidade, 1), 0);
        }
    }
}
