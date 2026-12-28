mod calculo;

use calculo::{calcular, prob_acertos, Aposta, Resultado, MAX_DEZENAS, MIN_DEZENAS};
use std::io::{self, Write};
use std::process::ExitCode;

const AJUDA: &str = "\
Estatística Mega Sena - calcula as chances de ganhar em um concurso

Uso:
  estatistica-mega-sena                    modo interativo (perguntas na tela)
  estatistica-mega-sena <QTD>x<DEZENAS>... quantidade de jogos x dezenas por jogo

Exemplos:
  estatistica-mega-sena 1x6                1 jogo de 6 dezenas
  estatistica-mega-sena 10x6 2x7 1x15      10 jogos de 6, 2 de 7 e 1 de 15";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help" || a == "--ajuda") {
        println!("{AJUDA}");
        return ExitCode::SUCCESS;
    }

    let interativo = args.is_empty();
    let apostas = if interativo {
        perguntar_apostas()
    } else {
        args.iter().map(|a| interpretar(a)).collect()
    };

    let codigo = match apostas.and_then(|a| calcular(&a).map(|r| (a, r))) {
        Ok((apostas, resultado)) => {
            mostrar(&apostas, &resultado);
            ExitCode::SUCCESS
        }
        Err(erro) => {
            eprintln!("Erro: {erro}");
            if !interativo {
                eprintln!("\n{AJUDA}");
            }
            ExitCode::FAILURE
        }
    };

    if interativo {
        // Mantém a janela aberta quando o programa é aberto com duplo clique.
        let _ = perguntar("\nPressione Enter para sair...");
    }
    codigo
}

/// Interpreta textos como "10x6" (10 jogos de 6 dezenas).
fn interpretar(texto: &str) -> Result<Aposta, String> {
    let invalido = || format!("não entendi \"{texto}\"; use o formato 10x6");
    let minusculo = texto.to_lowercase();
    let (qtd, dezenas) = minusculo.split_once('x').ok_or_else(invalido)?;
    Aposta::nova(
        qtd.trim().parse().map_err(|_| invalido())?,
        dezenas.trim().parse().map_err(|_| invalido())?,
    )
}

/// Lê uma linha; `None` significa fim da entrada.
fn perguntar(texto: &str) -> Result<Option<String>, String> {
    print!("{texto}");
    io::stdout().flush().map_err(|e| e.to_string())?;
    let mut linha = String::new();
    let lidos = io::stdin().read_line(&mut linha).map_err(|e| e.to_string())?;
    Ok((lidos > 0).then(|| linha.trim().to_string()))
}

fn perguntar_apostas() -> Result<Vec<Aposta>, String> {
    println!("=== Estatística Mega Sena ===");
    println!("Informe cada tipo de jogo. Deixe em branco para calcular.\n");

    let mut apostas = Vec::new();
    loop {
        let pergunta = format!("Dezenas por jogo ({MIN_DEZENAS} a {MAX_DEZENAS}): ");
        let dezenas = match perguntar(&pergunta)? {
            None => return Ok(apostas),
            Some(t) if t.is_empty() => {
                if apostas.is_empty() {
                    println!("  Informe pelo menos um tipo de jogo.");
                    continue;
                }
                return Ok(apostas);
            }
            Some(t) => t,
        };
        let Some(qtd) = perguntar("Quantos jogos desse tipo: ")? else {
            return Ok(apostas);
        };
        match interpretar(&format!("{qtd}x{dezenas}")) {
            Ok(aposta) => {
                apostas.push(aposta);
                println!("  Adicionado.\n");
            }
            Err(_) if qtd.parse::<u64>().is_err() || dezenas.parse::<u64>().is_err() => {
                println!("  Digite apenas números inteiros.\n");
            }
            Err(erro) => println!("  Inválido: {erro}.\n"),
        }
    }
}

fn mostrar(apostas: &[Aposta], r: &Resultado) {
    println!("\nChance de CADA jogo, por tipo (1 em ...)");
    println!(
        "{:>12} {:>8} {:>14} {:>12} {:>10}",
        "Jogos", "Dezenas", "Sena", "Quina", "Quadra"
    );
    for a in apostas {
        println!(
            "{:>12} {:>8} {:>14} {:>12} {:>10}",
            milhares(a.quantidade),
            a.dezenas,
            um_em(prob_acertos(a.dezenas, 6)),
            um_em(prob_acertos(a.dezenas, 5)),
            um_em(prob_acertos(a.dezenas, 4)),
        );
    }

    println!("\nChance do CONJUNTO em um concurso");
    linha("Sena", r.sena);
    linha("Quina ou melhor", r.quina_ou_mais);
    linha("Quadra ou melhor", r.quadra_ou_mais);

    println!("\nTotal de jogos:       {}", milhares(r.total_jogos));
    println!("Apostas simples:      {}", milhares(r.total_combinacoes));
    println!("Custo estimado:       R$ {},00", milhares(r.custo));

    if r.total_jogos > 1 {
        println!("\nA chance da sena supõe que os jogos não repetem combinações.");
        println!("Quina e quadra do conjunto são estimativas para jogos aleatórios.");
    }
}

fn linha(nome: &str, p: f64) {
    println!("  {nome:<18} 1 em {:<14} ({}%)", um_em(p), porcentagem(p));
}

/// "1 em X": com uma casa decimal quando X é pequeno.
fn um_em(p: f64) -> String {
    let x = 1.0 / p;
    if x < 100.0 {
        format!("{x:.1}").replace('.', ",")
    } else {
        milhares(x.round() as u64)
    }
}

/// Porcentagem com casas suficientes para mostrar valores muito pequenos.
fn porcentagem(p: f64) -> String {
    let pct = p * 100.0;
    let casas = if pct >= 1.0 {
        2
    } else {
        (2 - pct.log10().floor() as i32).max(2) as usize
    };
    format!("{pct:.casas$}").replace('.', ",")
}

/// Separa milhares com ponto: 50063860 -> "50.063.860".
fn milhares(n: u64) -> String {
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

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn interpreta_argumentos() {
        assert_eq!(interpretar("10x6"), Aposta::nova(10, 6));
        assert_eq!(interpretar("2X7"), Aposta::nova(2, 7));
        for ruim in ["", "10", "x6", "10x", "axb", "-1x6", "1x5", "1x21", "0x6"] {
            assert!(interpretar(ruim).is_err(), "deveria rejeitar {ruim:?}");
        }
    }

    #[test]
    fn formata_numeros() {
        assert_eq!(milhares(6), "6");
        assert_eq!(milhares(1_000), "1.000");
        assert_eq!(milhares(50_063_860), "50.063.860");
        assert_eq!(um_em(0.5), "2,0");
        assert_eq!(porcentagem(0.125), "12,50");
        assert_eq!(porcentagem(1.0 / 50_063_860.0), "0,00000200");
    }
}
