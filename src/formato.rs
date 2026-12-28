//! Formatação de números no padrão brasileiro.

/// Valor X de "1 em X": com uma casa decimal quando X é pequeno.
pub fn um_em(p: f64) -> String {
    let x = 1.0 / p;
    if x < 100.0 {
        format!("{x:.1}").replace('.', ",")
    } else {
        milhares(x.round() as u64)
    }
}

/// Porcentagem com casas suficientes para mostrar valores muito pequenos.
pub fn porcentagem(p: f64) -> String {
    let pct = p * 100.0;
    let casas = if pct >= 1.0 {
        2
    } else {
        (2 - pct.log10().floor() as i32).max(2) as usize
    };
    format!("{pct:.casas$}%").replace('.', ",")
}

/// Separa milhares com ponto: 50063860 -> "50.063.860".
pub fn milhares(n: u64) -> String {
    let digitos = n.to_string();
    let mut saida = String::new();
    for (i, c) in digitos.chars().enumerate() {
        if i > 0 && (digitos.len() - i) % 3 == 0 {
            saida.push('.');
        }
        saida.push(c);
    }
    saida
}

pub fn reais(valor: u64) -> String {
    format!("R$ {},00", milhares(valor))
}

/// 3915892 -> "R$ 39.158,92".
pub fn centavos(valor: u64) -> String {
    format!("R$ {},{:02}", milhares(valor / 100), valor % 100)
}

/// "1 jogo" ou "1.000 jogos".
pub fn plural(n: u64, singular: &str, plural: &str) -> String {
    format!("{} {}", milhares(n), if n == 1 { singular } else { plural })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn formata_numeros() {
        assert_eq!(milhares(6), "6");
        assert_eq!(milhares(1_000), "1.000");
        assert_eq!(milhares(50_063_860), "50.063.860");
        assert_eq!(um_em(0.5), "2,0");
        assert_eq!(porcentagem(0.125), "12,50%");
        assert_eq!(porcentagem(1.0 / 50_063_860.0), "0,00000200%");
        assert_eq!(reais(30_174), "R$ 30.174,00");
        assert_eq!(centavos(3_915_892), "R$ 39.158,92");
        assert_eq!(centavos(1_005), "R$ 10,05");
        assert_eq!(plural(1, "jogo", "jogos"), "1 jogo");
        assert_eq!(plural(2_000, "jogo", "jogos"), "2.000 jogos");
    }
}
