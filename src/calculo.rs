//! Matemática da Mega-Sena: 6 dezenas sorteadas entre 60.

pub const DEZENAS_NO_VOLANTE: u64 = 60;
pub const DEZENAS_SORTEADAS: u64 = 6;
pub const MIN_DEZENAS: u64 = 6;
pub const MAX_DEZENAS: u64 = 20;
/// Preço da aposta simples (6 dezenas) em reais, vigente em 2026.
pub const PRECO_APOSTA_SIMPLES: u64 = 6;

/// Um tipo de jogo e quantos jogos desse tipo serão feitos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Aposta {
    pub quantidade: u64,
    pub dezenas: u64,
}

impl Aposta {
    pub fn nova(quantidade: u64, dezenas: u64) -> Result<Self, String> {
        if !(MIN_DEZENAS..=MAX_DEZENAS).contains(&dezenas) {
            return Err(format!(
                "um jogo deve ter de {MIN_DEZENAS} a {MAX_DEZENAS} dezenas (recebido: {dezenas})"
            ));
        }
        if quantidade == 0 {
            return Err("a quantidade de jogos deve ser pelo menos 1".to_string());
        }
        Ok(Self { quantidade, dezenas })
    }

    /// Quantas apostas simples de 6 dezenas cabem em um jogo deste tipo.
    pub fn combinacoes_por_jogo(&self) -> u64 {
        combinacoes(self.dezenas, DEZENAS_SORTEADAS)
    }
}

/// Chances do conjunto completo de jogos em um único concurso.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Resultado {
    pub total_jogos: u64,
    /// Total de apostas simples equivalentes.
    pub total_combinacoes: u64,
    pub custo: u64,
    pub sena: f64,
    pub quina_ou_mais: f64,
    pub quadra_ou_mais: f64,
}

/// Coeficiente binomial C(n, k).
pub fn combinacoes(n: u64, k: u64) -> u64 {
    if k > n {
        return 0;
    }
    let k = k.min(n - k);
    // A divisão é sempre exata: após cada passo o valor é C(n, i + 1).
    (0..k).fold(1, |acc, i| acc * (n - i) / (i + 1))
}

pub fn total_de_sorteios() -> u64 {
    combinacoes(DEZENAS_NO_VOLANTE, DEZENAS_SORTEADAS)
}

/// Probabilidade de um jogo com `dezenas` números conter exatamente `acertos`
/// das 6 dezenas sorteadas (distribuição hipergeométrica).
pub fn prob_acertos(dezenas: u64, acertos: u64) -> f64 {
    let favoraveis = combinacoes(dezenas, acertos)
        * combinacoes(DEZENAS_NO_VOLANTE - dezenas, DEZENAS_SORTEADAS - acertos);
    favoraveis as f64 / total_de_sorteios() as f64
}

/// Calcula as chances do conjunto de apostas.
///
/// - Sena: exata, desde que nenhuma combinação de 6 dezenas se repita entre os jogos.
/// - Quina e quadra: exatas para um único jogo. Para vários, dependem de quais
///   dezenas se repetem, então são estimadas como jogos aleatórios independentes.
pub fn calcular(apostas: &[Aposta]) -> Result<Resultado, String> {
    if apostas.is_empty() {
        return Err("informe pelo menos um jogo".to_string());
    }

    let total = total_de_sorteios();
    let total_combinacoes = apostas
        .iter()
        .try_fold(0u64, |acc, a| {
            acc.checked_add(a.quantidade.checked_mul(a.combinacoes_por_jogo())?)
        })
        .filter(|&c| c <= total)
        .ok_or_else(|| {
            format!("jogos demais: só existem {total} combinações, então haveria repetição")
        })?;

    Ok(Resultado {
        total_jogos: apostas.iter().map(|a| a.quantidade).sum(),
        total_combinacoes,
        custo: total_combinacoes * PRECO_APOSTA_SIMPLES,
        sena: total_combinacoes as f64 / total as f64,
        quina_ou_mais: prob_ao_menos_um(apostas, 5),
        quadra_ou_mais: prob_ao_menos_um(apostas, 4),
    })
}

/// Chance de ao menos um jogo ter `minimo` acertos ou mais.
fn prob_ao_menos_um(apostas: &[Aposta], minimo: u64) -> f64 {
    // 1 - Π(1 - p)^q, em logaritmo para não perder precisão com p muito pequeno.
    let ln_nenhum: f64 = apostas
        .iter()
        .map(|a| {
            let p: f64 = (minimo..=DEZENAS_SORTEADAS)
                .map(|k| prob_acertos(a.dezenas, k))
                .sum();
            a.quantidade as f64 * (-p).ln_1p()
        })
        .sum();
    -ln_nenhum.exp_m1()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn um_em(p: f64) -> u64 {
        (1.0 / p).round() as u64
    }

    #[test]
    fn coeficientes_binomiais() {
        assert_eq!(combinacoes(60, 6), 50_063_860);
        assert_eq!(combinacoes(20, 6), 38_760);
        assert_eq!(combinacoes(6, 6), 1);
        assert_eq!(combinacoes(5, 6), 0);
    }

    #[test]
    fn chances_conhecidas_por_tipo_de_jogo() {
        assert_eq!(um_em(prob_acertos(6, 6)), 50_063_860);
        assert_eq!(um_em(prob_acertos(6, 5)), 154_518);
        assert_eq!(um_em(prob_acertos(6, 4)), 2_332);
        assert_eq!(um_em(prob_acertos(7, 6)), 7_151_980);
        assert_eq!(um_em(prob_acertos(20, 6)), 1_292);
    }

    #[test]
    fn probabilidades_somam_um() {
        for dezenas in MIN_DEZENAS..=MAX_DEZENAS {
            let soma: f64 = (0..=6).map(|k| prob_acertos(dezenas, k)).sum();
            assert!((soma - 1.0).abs() < 1e-12);
        }
    }

    #[test]
    fn soma_jogos_de_tipos_diferentes() {
        let apostas = [Aposta::nova(10, 6).unwrap(), Aposta::nova(2, 7).unwrap()];
        let r = calcular(&apostas).unwrap();
        assert_eq!(r.total_jogos, 12);
        assert_eq!(r.total_combinacoes, 24);
        assert_eq!(r.custo, 144);
        assert_eq!(um_em(r.sena), 2_085_994);
        assert!(r.sena < r.quina_ou_mais && r.quina_ou_mais < r.quadra_ou_mais);
    }

    #[test]
    fn um_unico_jogo_e_exato() {
        let r = calcular(&[Aposta::nova(1, 8).unwrap()]).unwrap();
        let esperado = prob_acertos(8, 4) + prob_acertos(8, 5) + prob_acertos(8, 6);
        assert!((r.quadra_ou_mais - esperado).abs() < 1e-12);
    }

    #[test]
    fn rejeita_entradas_invalidas() {
        assert!(Aposta::nova(1, 5).is_err());
        assert!(Aposta::nova(1, 21).is_err());
        assert!(Aposta::nova(0, 6).is_err());
        assert!(calcular(&[]).is_err());
        assert!(calcular(&[Aposta::nova(50_063_861, 6).unwrap()]).is_err());
        assert!(calcular(&[Aposta::nova(u64::MAX, 20).unwrap()]).is_err());
    }

    #[test]
    fn todas_as_combinacoes_garantem_a_sena() {
        let r = calcular(&[Aposta::nova(50_063_860, 6).unwrap()]).unwrap();
        assert_eq!(r.sena, 1.0);
    }
}
