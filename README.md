# Estatística Mega Sena

Calculadora com janela para Windows, feita em Rust, que mostra as chances de ganhar na Mega-Sena. Você informa quantos jogos vai fazer e de que tipo (6 a 20 dezenas), e o programa mostra a chance de sena, quina e quadra, além do custo.

## Como usar

É preciso ter o [Rust](https://www.rust-lang.org/tools/install) instalado para compilar:

```
cargo build --release
```

O programa fica em `target/release/estatistica-mega-sena.exe`. Na janela:

1. Escolha quantas dezenas cada jogo terá.
2. Informe quantos jogos desse tipo vai fazer e clique em **Adicionar**.
3. Repita para outros tipos de jogo. As chances são atualizadas na hora.

## Resultados anteriores

A aba **Resultados anteriores** traz todos os concursos desde 1996, com dezenas, ganhadores e prêmios. Dá para buscar pelo número do concurso, pela data (`15/12/2026`, `12/2026` ou `/2026`) ou por dezenas que saíram juntas (`5 10 12`).

É só para consulta e funciona sem internet: os dados da [Caixa](https://loterias.caixa.gov.br/Paginas/Mega-Sena.aspx) ficam embutidos no programa. Para incluir concursos novos, baixe os dados e compile de novo:

```
powershell -ExecutionPolicy Bypass -File scripts\atualizar-historico.ps1
cargo build --release
```

## Novidades da versão 0.3.1

- Instruções de trabalho para o Claude Code (`CLAUDE.md` e `.claude/`).

## Novidades da versão 0.3

- Consulta ao histórico oficial de sorteios.

## Novidades da versão 0.2.1

- Paleta de cores azul no lugar da verde.

## Novidades da versão 0.2

- Janela gráfica no lugar do prompt de comando, feita com [egui](https://github.com/emilk/egui).
- O uso por linha de comando da versão 0.1 foi removido.

## Como o cálculo funciona

São sorteadas 6 dezenas entre 60, o que dá C(60, 6) = 50.063.860 resultados possíveis, todos com a mesma chance.

- **Cada jogo:** a chance de um jogo de `n` dezenas ter exatamente `k` acertos é `C(n, k) × C(60 − n, 6 − k) / C(60, 6)`.
- **Sena do conjunto:** soma das combinações de todos os jogos dividida por 50.063.860. É exata se os jogos não repetirem combinações de 6 dezenas.
- **Quina e quadra do conjunto:** com um só jogo, o valor é exato. Com vários, depende de quais dezenas se repetem entre eles, então o programa estima como se fossem jogos aleatórios independentes.

O custo usa R$ 6,00 por aposta simples, preço de 2026. Se mudar, altere `PRECO_APOSTA_SIMPLES` em `src/calculo.rs`.

## Testes

```
cargo test
```

## Aviso

Projeto educacional, sem vínculo com a Caixa. Ele não prevê resultados: todas as combinações têm a mesma chance em cada sorteio.
