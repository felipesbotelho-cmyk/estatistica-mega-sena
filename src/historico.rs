//! Resultados oficiais da Mega-Sena, embutidos no programa.
//!
//! O arquivo `dados/megasena.tsv` é gerado por `scripts/atualizar-historico.ps1`.
//! Os concursos posteriores são buscados por `atualizacao`.

const DADOS: &str = include_str!("../dados/megasena.tsv");

/// Ganhadores de uma faixa e o prêmio de cada um.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Faixa {
    pub ganhadores: u64,
    pub premio_centavos: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sorteio {
    pub concurso: u32,
    /// Data no formato dd/mm/aaaa.
    pub data: String,
    /// Dezenas em ordem crescente.
    pub dezenas: [u8; 6],
    pub sena: Faixa,
    pub quina: Faixa,
    pub quadra: Faixa,
    /// Cidades dos ganhadores da sena, como a Caixa informa.
    pub cidades: String,
}

/// Todos os sorteios, do mais recente para o mais antigo.
pub fn carregar() -> Vec<Sorteio> {
    let mut sorteios: Vec<Sorteio> = DADOS
        .lines()
        .map(|linha| interpretar(linha).unwrap_or_else(|| panic!("linha inválida: {linha:?}")))
        .collect();
    sorteios.reverse();
    sorteios
}

impl Sorteio {
    /// A linha de 15 colunas do arquivo, sem a quebra no fim.
    pub fn linha(&self) -> String {
        let dezenas = self.dezenas.map(|d| d.to_string()).join("\t");
        let faixas = [self.sena, self.quina, self.quadra]
            .map(|f| format!("{}\t{}", f.ganhadores, f.premio_centavos))
            .join("\t");
        format!(
            "{}\t{}\t{dezenas}\t{faixas}\t{}",
            self.concurso, self.data, self.cidades
        )
    }
}

/// Lê uma linha do arquivo, sem conferir se os valores fazem sentido.
pub fn interpretar(linha: &str) -> Option<Sorteio> {
    let campos: Vec<&str> = linha.split('\t').collect();
    if campos.len() != 15 {
        return None;
    }
    let mut dezenas = [0; 6];
    for (dezena, campo) in dezenas.iter_mut().zip(&campos[2..8]) {
        *dezena = campo.parse().ok()?;
    }
    let faixa = |i: usize| {
        Some(Faixa {
            ganhadores: campos[i].parse().ok()?,
            premio_centavos: campos[i + 1].parse().ok()?,
        })
    };
    Some(Sorteio {
        concurso: campos[0].parse().ok()?,
        data: campos[1].to_string(),
        dezenas,
        sena: faixa(8)?,
        quina: faixa(10)?,
        quadra: faixa(12)?,
        cidades: campos[14].to_string(),
    })
}

/// Lê dezenas separadas por espaço, vírgula ou traço, como "4 15 23".
pub fn ler_dezenas(texto: &str) -> Result<Vec<u8>, String> {
    texto
        .split(|c: char| c.is_whitespace() || ",;-".contains(c))
        .filter(|parte| !parte.is_empty())
        .map(|parte| match parte.parse() {
            Ok(n) if (1..=60).contains(&n) => Ok(n),
            _ => Err(format!("\"{parte}\" não é uma dezena de 1 a 60")),
        })
        .collect()
}

/// Sorteios que atendem aos dois filtros. Filtro vazio aceita tudo.
///
/// `consulta` é o número exato do concurso ou, se tiver barra, parte da data.
/// `dezenas` devem ter saído todas no mesmo sorteio.
pub fn filtrar<'a>(
    sorteios: &'a [Sorteio],
    consulta: &str,
    dezenas: &[u8],
) -> Result<Vec<&'a Sorteio>, String> {
    let consulta = consulta.trim();
    let numero: Option<u32> = if consulta.is_empty() || consulta.contains('/') {
        None
    } else {
        Some(
            consulta
                .parse()
                .map_err(|_| "digite o número do concurso ou uma data como 12/2026".to_string())?,
        )
    };
    Ok(sorteios
        .iter()
        .filter(|s| match numero {
            Some(n) => s.concurso == n,
            None => s.data.contains(consulta),
        })
        .filter(|s| dezenas.iter().all(|d| s.dezenas.contains(d)))
        .collect())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn dados_embutidos_sao_validos() {
        let sorteios = carregar();
        assert!(sorteios.len() >= 3099);
        for (i, s) in sorteios.iter().rev().enumerate() {
            assert_eq!(s.concurso as usize, i + 1, "sequência de concursos");
            assert!(s.dezenas.windows(2).all(|d| d[0] < d[1]), "concurso {}", s.concurso);
            assert!(s.dezenas[0] >= 1 && s.dezenas[5] <= 60);
            assert_eq!(s.data.len(), 10);
        }
    }

    #[test]
    fn linha_escrita_e_igual_a_lida() {
        for linha in DADOS.lines() {
            assert_eq!(interpretar(linha).unwrap().linha(), linha);
        }
    }

    #[test]
    fn primeiro_concurso_confere() {
        let sorteios = carregar();
        let primeiro = sorteios.last().unwrap();
        assert_eq!(primeiro.data, "11/03/1996");
        assert_eq!(primeiro.dezenas, [4, 5, 30, 33, 41, 52]);
        assert_eq!(primeiro.sena.ganhadores, 0);
        assert_eq!(primeiro.quina, Faixa { ganhadores: 17, premio_centavos: 3_915_892 });
    }

    #[test]
    fn filtra_por_concurso_data_e_dezenas() {
        let s = carregar();
        assert_eq!(filtrar(&s, "", &[]).unwrap().len(), s.len());
        assert_eq!(filtrar(&s, " 3099 ", &[]).unwrap()[0].data, "15/12/2026");
        assert_eq!(filtrar(&s, "11/03/1996", &[]).unwrap()[0].concurso, 1);
        assert!(filtrar(&s, "/1996", &[]).unwrap().iter().all(|x| x.data.ends_with("1996")));
        let achados = filtrar(&s, "", &[52, 4, 5, 30, 33, 41]).unwrap();
        assert!(achados.iter().any(|x| x.concurso == 1));
        assert!(filtrar(&s, "999999", &[]).unwrap().is_empty());
        assert!(filtrar(&s, "abc", &[]).is_err());
    }

    #[test]
    fn le_dezenas_digitadas() {
        assert_eq!(ler_dezenas("04 15,23-60"), Ok(vec![4, 15, 23, 60]));
        assert_eq!(ler_dezenas("  "), Ok(vec![]));
        assert!(ler_dezenas("61").is_err());
        assert!(ler_dezenas("0").is_err());
        assert!(ler_dezenas("x").is_err());
    }
}
