# Estatística Mega Sena

Calculadora em Rust das chances de ganhar na Mega-Sena. Você informa quantos jogos vai fazer e de que tipo (6 a 20 dezenas), e o programa mostra a chance de sena, quina e quadra, além do custo.

## Como usar

É preciso ter o [Rust](https://www.rust-lang.org/tools/install) instalado.

Modo interativo, com perguntas na tela:

```
cargo run --release
```

Direto na linha de comando, no formato `<quantidade>x<dezenas>`:

```
cargo run --release -- 10x6 2x7 1x15
```

Esse exemplo calcula 10 jogos de 6 dezenas, 2 de 7 e 1 de 15.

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
