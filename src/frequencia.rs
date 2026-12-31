//! Dezenas mais sorteadas e criação de jogos a partir delas.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};

use crate::calculo::{combinacoes, DEZENAS_NO_VOLANTE, DEZENAS_SORTEADAS};
use crate::historico::Sorteio;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Contagem {
    pub dezena: u8,
    pub vezes: u64,
}

/// As 60 dezenas, da mais para a menos sorteada; no empate, a menor primeiro.
///
/// `sorteios` vai do mais recente para o mais antigo, e só os `concursos`
/// primeiros entram na conta.
pub fn ranking(sorteios: &[Sorteio], concursos: usize) -> Vec<Contagem> {
    let mut contagens: Vec<Contagem> = (1..=DEZENAS_NO_VOLANTE as u8)
        .map(|dezena| Contagem { dezena, vezes: 0 })
        .collect();
    for s in sorteios.iter().take(concursos) {
        for d in s.dezenas {
            contagens[usize::from(d) - 1].vezes += 1;
        }
    }
    contagens.sort_by(|a, b| b.vezes.cmp(&a.vezes).then(a.dezena.cmp(&b.dezena)));
    contagens
}

/// Quantas vezes se espera que cada dezena saia em `concursos` sorteios.
pub fn media_esperada(concursos: usize) -> f64 {
    concursos as f64 * DEZENAS_SORTEADAS as f64 / DEZENAS_NO_VOLANTE as f64
}

/// Gerador de números aleatórios xorshift, suficiente para montar jogos.
pub struct Gerador(u64);

impl Gerador {
    pub fn novo(semente: u64) -> Self {
        // O xorshift fica preso no zero.
        Self(semente.max(1))
    }

    /// Semente diferente a cada chamada.
    pub fn aleatorio() -> Self {
        Self::novo(RandomState::new().build_hasher().finish())
    }

    /// Número de 0 até `limite - 1`.
    fn abaixo_de(&mut self, limite: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % limite as u64) as usize
    }
}

/// Até `quantidade` jogos diferentes de `dezenas` números tirados de `base`.
///
/// Se a base não permitir tantos jogos diferentes, devolve todos os possíveis.
pub fn gerar_jogos(
    base: &[u8],
    dezenas: usize,
    quantidade: usize,
    gerador: &mut Gerador,
) -> Vec<Vec<u8>> {
    if dezenas == 0 || dezenas > base.len() {
        return Vec::new();
    }
    let mut ordenada = base.to_vec();
    ordenada.sort_unstable();

    if combinacoes(base.len() as u64, dezenas as u64) <= quantidade as u64 {
        let mut todos = Vec::new();
        subconjuntos(&ordenada, dezenas, &mut Vec::new(), &mut |jogo| {
            todos.push(jogo.to_vec())
        });
        return todos;
    }

    let mut jogos: Vec<Vec<u8>> = Vec::with_capacity(quantidade);
    while jogos.len() < quantidade {
        // Embaralha só o começo da lista (Fisher-Yates parcial).
        let mut sacola = ordenada.clone();
        for i in 0..dezenas {
            let j = i + gerador.abaixo_de(sacola.len() - i);
            sacola.swap(i, j);
        }
        sacola.truncate(dezenas);
        sacola.sort_unstable();
        if !jogos.contains(&sacola) {
            jogos.push(sacola);
        }
    }
    jogos
}

/// Quantas combinações DISTINTAS de 6 dezenas os jogos cobrem.
pub fn combinacoes_cobertas(jogos: &[Vec<u8>]) -> u64 {
    // Cada combinação vira um número com um bit por dezena; ordenar e tirar os
    // repetidos conta cada uma só uma vez.
    let mut cobertas: Vec<u64> = Vec::new();
    for jogo in jogos {
        subconjuntos(jogo, DEZENAS_SORTEADAS as usize, &mut Vec::new(), &mut |c| {
            cobertas.push(c.iter().fold(0, |mascara, d| mascara | 1u64 << (d - 1)));
        });
    }
    cobertas.sort_unstable();
    cobertas.dedup();
    cobertas.len() as u64
}

/// Chama `usar` para cada subconjunto de `tamanho` elementos, em ordem.
fn subconjuntos(itens: &[u8], tamanho: usize, atual: &mut Vec<u8>, usar: &mut impl FnMut(&[u8])) {
    if atual.len() == tamanho {
        usar(atual);
        return;
    }
    let faltam = tamanho - atual.len();
    for (i, &item) in itens.iter().enumerate() {
        if itens.len() - i < faltam {
            break;
        }
        atual.push(item);
        subconjuntos(&itens[i + 1..], tamanho, atual, usar);
        atual.pop();
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::historico::{carregar, Faixa};

    fn sorteio(dezenas: [u8; 6]) -> Sorteio {
        let faixa = Faixa { ganhadores: 0, premio_centavos: 0 };
        Sorteio {
            concurso: 1,
            data: "01/01/2000".to_string(),
            dezenas,
            sena: faixa,
            quina: faixa,
            quadra: faixa,
            cidades: String::new(),
        }
    }

    #[test]
    fn ordena_por_vezes_e_depois_pela_dezena() {
        let sorteios = [
            sorteio([10, 20, 30, 40, 50, 60]),
            sorteio([1, 2, 3, 4, 5, 60]),
        ];
        let r = ranking(&sorteios, sorteios.len());
        assert_eq!(r.len(), 60);
        assert_eq!(r[0], Contagem { dezena: 60, vezes: 2 });
        let seguintes: Vec<u8> = r[1..11].iter().map(|c| c.dezena).collect();
        assert_eq!(seguintes, [1, 2, 3, 4, 5, 10, 20, 30, 40, 50]);
        assert_eq!(r[59], Contagem { dezena: 59, vezes: 0 });
    }

    #[test]
    fn considera_so_os_ultimos_concursos() {
        let sorteios = [
            sorteio([1, 2, 3, 4, 5, 6]),
            sorteio([7, 8, 9, 10, 11, 12]),
        ];
        let r = ranking(&sorteios, 1);
        assert_eq!(r.iter().map(|c| c.vezes).sum::<u64>(), 6);
        assert_eq!(r[0].dezena, 1);

        let todos = carregar();
        let soma: u64 = ranking(&todos, 100).iter().map(|c| c.vezes).sum();
        assert_eq!(soma, 600);
        let soma: u64 = ranking(&todos, usize::MAX).iter().map(|c| c.vezes).sum();
        assert_eq!(soma, todos.len() as u64 * 6);
        assert_eq!(media_esperada(500), 50.0);
    }

    #[test]
    fn gera_jogos_distintos_dentro_da_base() {
        let base = [33, 5, 10, 53, 4, 42, 17, 23, 41];
        for semente in 0..50 {
            let jogos = gerar_jogos(&base, 7, 30, &mut Gerador::novo(semente));
            assert_eq!(jogos.len(), 30);
            for (i, jogo) in jogos.iter().enumerate() {
                assert_eq!(jogo.len(), 7);
                assert!(jogo.windows(2).all(|d| d[0] < d[1]));
                assert!(jogo.iter().all(|d| base.contains(d)));
                assert!(!jogos[..i].contains(jogo));
            }
        }
    }

    #[test]
    fn gera_todos_quando_a_base_nao_permite_mais() {
        let base = [1, 2, 3, 4, 5, 6, 7];
        let jogos = gerar_jogos(&base, 6, 50, &mut Gerador::novo(1));
        assert_eq!(jogos.len(), 7);
        assert_eq!(combinacoes_cobertas(&jogos), 7);
        assert_eq!(gerar_jogos(&base, 7, 50, &mut Gerador::novo(1)), [base.to_vec()]);
        assert!(gerar_jogos(&base, 8, 1, &mut Gerador::novo(1)).is_empty());
    }

    #[test]
    fn nao_conta_combinacoes_repetidas() {
        let a = vec![1, 2, 3, 4, 5, 6, 7];
        let b = vec![1, 2, 3, 4, 5, 6, 8];
        // Cada jogo tem 7 combinações, e uma delas (1 a 6) está nos dois.
        assert_eq!(combinacoes_cobertas(&[a.clone(), b]), 13);
        assert_eq!(combinacoes_cobertas(&[a.clone(), a]), 7);
        assert_eq!(combinacoes_cobertas(&[vec![55, 56, 57, 58, 59, 60]]), 1);
        assert_eq!(combinacoes_cobertas(&[(41..=60).collect()]), 38_760);
    }
}
