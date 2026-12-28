# Estatística Mega Sena

Programa de janela para Windows, em Rust com egui, que calcula as chances na Mega-Sena e permite consultar os resultados anteriores. Responda sempre em português do Brasil e em linguagem simples.

## Papéis

| Papel | Modelo e esforço | Onde está definido | O que faz |
|---|---|---|---|
| Orquestrador | Sonnet, médio | `.claude/settings.json` | Conversa com o usuário, planeja, delega, confere e publica |
| Executor | Sonnet, médio | `.claude/agents/executor.md` | Implementa uma tarefa bem definida e a testa |
| Advisor | Opus, alto | `.claude/agents/advisor.md` | Verifica, discute, avalia e audita. Não altera arquivos |

O usuário autorizou o uso desses agentes neste projeto, sem pedir a cada vez.

1. O orquestrador entende o pedido e divide o trabalho. Ajuste de poucas linhas ele mesmo faz.
2. O resto vai para um ou mais executores. Cada um recebe objetivo, arquivos envolvidos e critério de pronto. Dois executores nunca mexem no mesmo arquivo ao mesmo tempo.
3. O advisor é consultado antes de decisões difíceis de desfazer (arquitetura, dependência nova, mudança no cálculo) e revisa toda mudança de versão média ou maior antes da publicação. Em versão mínima, a revisão é opcional.
4. Problema grave apontado pelo advisor é corrigido antes de publicar. Se houver discordância, o orquestrador leva a questão ao usuário.
5. O orquestrador confere o resultado por conta própria; relatório de agente não é prova.

## Versões

Toda alteração no projeto muda a versão em `Cargo.toml`, no formato MAIOR.MÉDIA.MÍNIMA:

- **Mínima** (0.3.0 → 0.3.1): coisa pequena, como correção, texto, cor, configuração ou atualização do histórico.
- **Média** (0.3.1 → 0.4.0): atualização um pouco maior, como função ou tela nova.
- **Maior** (0.4.0 → 1.0.0): lançamento de verdade. Só quando o usuário disser que é um lançamento; na dúvida, pergunte.

Ao subir um número, os que estão à direita voltam a zero. Acrescente a novidade no `README.md`.

## Publicação

O usuário autorizou publicar toda nova versão no GitHub, sem pedir de novo. Para cada versão:

1. `cargo build --release` e `cargo test --release` passam. Se algo falhar, não publique: corrija ou avise.
2. Se a tela mudou, abra o programa e confira o visual.
3. Em versão média ou maior, o advisor revisou e os problemas graves foram corrigidos.
4. Adicione os arquivos pelo nome e confira com `git status` e `git diff --cached` (o `git diff` simples não mostra arquivos novos). O repositório é público: nada de senhas, tokens, dados pessoais ou caminhos da pasta do usuário.
5. Commit com a mensagem `Versão X.Y.Z: resumo`, tag `vX.Y.Z` e `git push origin main vX.Y.Z`.
6. Confirme com `git ls-remote origin` que a tag e a `main` chegaram.

Nunca use `push --force` nem mova uma tag já publicada. O e-mail dos commits é o anônimo do GitHub, já configurado no repositório; não troque.

## Notas técnicas

- `src/calculo.rs`: matemática. `src/historico.rs`: dados e filtros. `src/tela_historico.rs`: tela de resultados. `src/main.rs`: janela e calculadora. `src/formato.rs`: números no padrão brasileiro.
- `dados/megasena.tsv` é gerado por `scripts/atualizar-historico.ps1` a partir da planilha oficial da Caixa. Não edite à mão.
- `patches/windows-link` permite compilar com o Rust GNU sem instalar o MinGW. Não remova sem testar a compilação.
- Se `cargo`, `git` ou `gh` não forem encontrados, recarregue o PATH da máquina e do usuário no PowerShell.
- A compilação falha se o programa estiver aberto. Peça ao usuário para fechá-lo; não encerre o processo dele.
- Testes e compilação usam `--release` para aproveitar as dependências já compiladas.
