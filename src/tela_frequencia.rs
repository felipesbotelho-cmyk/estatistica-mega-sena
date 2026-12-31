//! Tela das dezenas mais sorteadas e da criação de jogos com elas.

use std::ops::RangeInclusive;

use crate::calculo::{
    combinacoes, total_de_sorteios, MAX_DEZENAS, MIN_DEZENAS, PRECO_APOSTA_SIMPLES,
};
use crate::formato::{milhares, plural, porcentagem, reais, um_em};
use crate::frequencia::{
    combinacoes_cobertas, gerar_jogos, media_esperada, ranking, Contagem, Gerador,
};
use crate::historico::Sorteio;
use crate::periodo::{concursos_no_periodo, quantidade_maxima, Unidade};
use crate::{cartao, suave, titulo, AZUL, AZUL_CLARO, TEXTO, TEXTO_SUAVE};
use eframe::egui::{self, Align2, Color32, FontId, Frame, Rect, RichText, Sense};

/// Formas de escolher o período; `None` é por número de concursos.
const TIPOS: [(Option<Unidade>, &str); 4] = [
    (None, "Concursos"),
    (Some(Unidade::Semanas), "Semanas"),
    (Some(Unidade::Meses), "Meses"),
    (Some(Unidade::Anos), "Anos"),
];
/// Opções do filtro por concursos; `None` são todos.
const PERIODOS: [Option<usize>; 4] = [None, Some(500), Some(100), Some(50)];
const MAX_JOGOS: u64 = 50;
const ALTURA_LINHA: f32 = 30.0;

/// Jogos criados e os números calculados uma única vez, ao gerar.
struct Gerados {
    jogos: Vec<Vec<u8>>,
    pedidos: u64,
    custo: u64,
    cobertas: u64,
}

pub struct TelaFrequencia {
    /// Unidade de tempo em uso, ou `None` para filtrar por concursos.
    unidade: Option<Unidade>,
    periodo: Option<usize>,
    /// Cada unidade guarda a própria quantidade.
    semanas: u64,
    meses: u64,
    anos: u64,
    base: u64,
    dezenas: u64,
    quantidade: u64,
    gerados: Option<Gerados>,
}

impl Default for TelaFrequencia {
    fn default() -> Self {
        Self {
            unidade: None,
            periodo: None,
            semanas: 4,
            meses: 6,
            anos: 1,
            base: 15,
            dezenas: MIN_DEZENAS,
            quantidade: 1,
            gerados: None,
        }
    }
}

impl TelaFrequencia {
    /// Os jogos criados com o histórico anterior deixam de valer.
    pub fn historico_novo(&mut self) {
        self.gerados = None;
    }

    pub fn mostrar(&mut self, ui: &mut egui::Ui, sorteios: &[Sorteio]) {
        aviso(ui);
        let filtros = self.filtros();
        ui.columns(2, |colunas| {
            rolagem(&mut colunas[0], "ranking", |ui| self.mostrar_ranking(ui, sorteios));
            rolagem(&mut colunas[1], "jogos", |ui| self.mostrar_jogos(ui, sorteios));
        });
        // Jogos antigos não valem para filtros novos.
        if self.filtros() != filtros {
            self.gerados = None;
            ui.ctx().request_repaint();
        }
    }

    fn filtros(&self) -> impl PartialEq {
        (
            (self.unidade, self.periodo, self.semanas, self.meses, self.anos),
            (self.base, self.dezenas, self.quantidade),
        )
    }

    fn quantidade_de(&mut self, unidade: Unidade) -> &mut u64 {
        match unidade {
            Unidade::Semanas => &mut self.semanas,
            Unidade::Meses => &mut self.meses,
            Unidade::Anos => &mut self.anos,
        }
    }

    /// Quantos concursos, a partir do mais recente, entram no período.
    fn concursos(&self, sorteios: &[Sorteio]) -> usize {
        match self.unidade {
            None => self.periodo.unwrap_or(usize::MAX).min(sorteios.len()),
            Some(unidade) => {
                let quantidade = match unidade {
                    Unidade::Semanas => self.semanas,
                    Unidade::Meses => self.meses,
                    Unidade::Anos => self.anos,
                };
                concursos_no_periodo(sorteios, unidade, quantidade)
            }
        }
    }

    fn mostrar_periodo(&mut self, ui: &mut egui::Ui, sorteios: &[Sorteio]) {
        ui.horizontal_wrapped(|ui| {
            ui.label("Período por:");
            for (unidade, nome) in TIPOS {
                if opcao(ui, nome, unidade == self.unidade).clicked() {
                    self.unidade = unidade;
                }
            }
        });
        let Some(unidade) = self.unidade else {
            ui.horizontal_wrapped(|ui| {
                for periodo in PERIODOS {
                    let nome = match periodo {
                        None => "Todos".to_string(),
                        Some(n) => format!("Últimos {n}"),
                    };
                    if opcao(ui, &nome, periodo == self.periodo).clicked() {
                        self.periodo = periodo;
                    }
                }
            });
            return;
        };
        let rotulo = match unidade {
            Unidade::Semanas => "Quantidade de semanas:",
            Unidade::Meses => "Quantidade de meses:",
            Unidade::Anos => "Quantidade de anos:",
        };
        let maximo = quantidade_maxima(sorteios, unidade);
        seletor(ui, rotulo, self.quantidade_de(unidade), 1..=maximo);
    }

    /// Dezenas por jogo em uso. A escolha do usuário é mantida enquanto ele digita a base.
    fn dezenas_por_jogo(&self) -> u64 {
        self.dezenas.min(MAX_DEZENAS.min(self.base))
    }

    pub(crate) fn gerar(&mut self, sorteios: &[Sorteio]) {
        let base: Vec<u8> = ranking(sorteios, self.concursos(sorteios))
            .iter()
            .take(self.base as usize)
            .map(|c| c.dezena)
            .collect();
        let jogos = gerar_jogos(
            &base,
            self.dezenas_por_jogo() as usize,
            self.quantidade as usize,
            &mut Gerador::aleatorio(),
        );
        self.gerados = Some(Gerados {
            pedidos: self.quantidade,
            // Todas as apostas são pagas, inclusive as combinações repetidas.
            custo: jogos.len() as u64 * combinacoes(self.dezenas_por_jogo(), 6) * PRECO_APOSTA_SIMPLES,
            cobertas: combinacoes_cobertas(&jogos),
            jogos,
        });
    }

    fn mostrar_ranking(&mut self, ui: &mut egui::Ui, sorteios: &[Sorteio]) {
        cartao().show(ui, |ui| {
            ui.set_width(ui.available_width());
            titulo(ui, "Dezenas mais sorteadas");
            self.mostrar_periodo(ui, sorteios);

            let concursos = self.concursos(sorteios);
            let contagens = ranking(sorteios, concursos);
            let media = format!("{:.1}", media_esperada(concursos)).replace('.', ",");
            // O mais recente está no começo da lista.
            if let Some(analisados) = sorteios.get(..concursos) {
                if let (Some(fim), Some(inicio)) = (analisados.first(), analisados.last()) {
                    ui.label(
                        RichText::new(format!("De {} a {}", inicio.data, fim.data)).strong(),
                    );
                    suave(
                        ui,
                        &format!(
                            "O período conta para trás a partir do último concurso do \
                             histórico ({}), e não de hoje.",
                            fim.data
                        ),
                    );
                }
            }
            suave(
                ui,
                &format!(
                    "{} analisados. Média esperada: {media} vezes por dezena.",
                    plural(concursos as u64, "concurso", "concursos")
                ),
            );
            suave(ui, "Em azul escuro, as dezenas usadas como base dos jogos. No empate, entra a menor.");
            ui.add_space(4.0);

            ui.spacing_mut().item_spacing.y = 0.0;
            let maior = contagens.first().map_or(1, |c| c.vezes.max(1));
            for (i, c) in contagens.iter().enumerate() {
                linha(ui, i, *c, concursos, maior, (i as u64) < self.base);
            }
        });
    }

    fn mostrar_jogos(&mut self, ui: &mut egui::Ui, sorteios: &[Sorteio]) {
        cartao().show(ui, |ui| {
            ui.set_width(ui.available_width());
            titulo(ui, "Criar jogos");
            seletor(ui, "Usar as dezenas mais sorteadas:", &mut self.base, MIN_DEZENAS..=60);
            let maximo = MAX_DEZENAS.min(self.base);
            let em_uso = self.dezenas_por_jogo();
            let mut escolha = em_uso;
            seletor(ui, "Dezenas em cada jogo:", &mut escolha, MIN_DEZENAS..=maximo);
            if escolha != em_uso {
                self.dezenas = escolha;
            }
            seletor(ui, "Quantidade de jogos:", &mut self.quantidade, 1..=MAX_JOGOS);
            ui.add_space(4.0);
            let botao =
                egui::Button::new(RichText::new("Gerar jogos").color(Color32::WHITE).strong())
                    .fill(AZUL);
            if ui.add_sized([ui.available_width(), 40.0], botao).clicked() {
                self.gerar(sorteios);
            }
        });

        let Some(gerados) = &self.gerados else {
            return;
        };
        ui.add_space(4.0);
        cartao().show(ui, |ui| {
            ui.set_width(ui.available_width());
            titulo(ui, "Jogos criados");
            let total = gerados.jogos.len() as u64;
            if total < gerados.pedidos {
                suave(
                    ui,
                    &format!(
                        "Só existem {} com essa base, e todos foram criados.",
                        plural(total, "jogo diferente", "jogos diferentes")
                    ),
                );
            }
            ui.label(
                RichText::new(format!(
                    "Custo: {} ({})",
                    reais(gerados.custo),
                    plural(total, "jogo", "jogos")
                ))
                .strong(),
            );
            let chance = gerados.cobertas as f64 / total_de_sorteios() as f64;
            ui.label(
                RichText::new(format!(
                    "Chance de sena: 1 em {} ({})",
                    um_em(chance),
                    porcentagem(chance)
                ))
                .strong(),
            );
            suave(
                ui,
                &format!(
                    "{} de 6 dezenas.",
                    plural(
                        gerados.cobertas,
                        "combinação diferente",
                        "combinações diferentes"
                    )
                ),
            );
            for (i, jogo) in gerados.jogos.iter().enumerate() {
                ui.add_space(4.0);
                suave(ui, &format!("Jogo {}", milhares(i as u64 + 1)));
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
                    for &d in jogo {
                        let (area, resposta) =
                            ui.allocate_exact_size(egui::vec2(28.0, 28.0), Sense::hover());
                        bola(ui, area, d, true);
                        resposta.widget_info(|| {
                            let texto = d.to_string();
                            egui::WidgetInfo::labeled(egui::Role::Label, true, texto)
                        });
                    }
                });
            }
        });
    }
}

/// Faixa fixa no alto da tela.
fn aviso(ui: &mut egui::Ui) {
    Frame::new()
        .fill(AZUL_CLARO)
        .corner_radius(8)
        .inner_margin(egui::Margin::symmetric(14, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                "Atenção: cada sorteio é independente. Ter saído mais no passado não aumenta \
                 a chance de uma dezena sair.",
            );
        });
}

/// Botão de escolha, azul escuro quando marcado.
fn opcao(ui: &mut egui::Ui, nome: &str, marcada: bool) -> egui::Response {
    let (fundo, cor) = if marcada {
        (AZUL, Color32::WHITE)
    } else {
        (AZUL_CLARO, TEXTO)
    };
    ui.add(egui::Button::new(RichText::new(nome).color(cor)).fill(fundo))
}

/// Área com rolagem própria para cada coluna.
fn rolagem(ui: &mut egui::Ui, nome: &str, conteudo: impl FnOnce(&mut egui::Ui)) {
    egui::ScrollArea::vertical()
        .id_salt(nome)
        .auto_shrink([false, false])
        .show(ui, conteudo);
}

fn seletor(ui: &mut egui::Ui, rotulo: &str, valor: &mut u64, limites: RangeInclusive<u64>) {
    ui.horizontal(|ui| {
        let id = ui
            .add_sized(
                [230.0, 34.0],
                egui::Label::new(rotulo).halign(egui::Align::Min),
            )
            .id;
        if ui.add_sized([34.0, 34.0], egui::Button::new("−")).clicked() {
            *valor = valor.saturating_sub(1).max(*limites.start());
        }
        ui.add_sized(
            [60.0, 34.0],
            egui::DragValue::new(valor).range(limites.clone()),
        )
        .labelled_by(id);
        if ui.add_sized([34.0, 34.0], egui::Button::new("+")).clicked() {
            *valor = (*valor + 1).min(*limites.end());
        }
    });
}

/// Uma linha do ranking: posição, dezena, vezes, percentual e barra.
fn linha(
    ui: &mut egui::Ui,
    posicao: usize,
    c: Contagem,
    concursos: usize,
    maior: u64,
    na_base: bool,
) {
    let tamanho = egui::vec2(ui.available_width(), ALTURA_LINHA);
    let (area, resposta) = ui.allocate_exact_size(tamanho, Sense::hover());
    let ponto = |x: f32| area.left_center() + egui::vec2(x, 0.0);
    let escrever = |x: f32, texto: String, cor: Color32| {
        ui.painter().text(
            ponto(x),
            Align2::LEFT_CENTER,
            texto,
            FontId::proportional(14.0),
            cor,
        );
    };

    let vezes = plural(c.vezes, "vez", "vezes");
    let percentual = c.vezes as f64 * 100.0 / concursos.max(1) as f64;
    let percentual = format!("{percentual:.1}%").replace('.', ",");
    let descricao = format!("{}º: dezena {}, {vezes}, {percentual}", posicao + 1, c.dezena);

    escrever(0.0, format!("{}º", posicao + 1), TEXTO_SUAVE);
    let centro = ponto(52.0);
    bola(
        ui,
        Rect::from_center_size(centro, egui::vec2(26.0, 26.0)),
        c.dezena,
        na_base,
    );
    escrever(78.0, vezes, TEXTO);
    escrever(170.0, percentual, TEXTO_SUAVE);

    // Barra proporcional à dezena mais sorteada.
    let inicio = area.left() + 230.0;
    let largura = (area.right() - inicio).max(0.0) * c.vezes as f32 / maior as f32;
    let barra = Rect::from_min_size(
        egui::pos2(inicio, area.center().y - 4.0),
        egui::vec2(largura, 8.0),
    );
    ui.painter()
        .rect_filled(barra, 4, if na_base { AZUL } else { AZUL_CLARO });

    resposta.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Label, true, descricao.clone())
    });
}

fn bola(ui: &egui::Ui, area: Rect, dezena: u8, destaque: bool) {
    let (fundo, cor) = if destaque {
        (AZUL, Color32::WHITE)
    } else {
        (AZUL_CLARO, TEXTO)
    };
    ui.painter()
        .circle_filled(area.center(), area.width() / 2.0, fundo);
    ui.painter().text(
        area.center(),
        Align2::CENTER_CENTER,
        format!("{dezena:02}"),
        FontId::proportional(14.0),
        cor,
    );
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::historico::carregar;

    #[test]
    fn base_menor_nao_apaga_a_escolha_de_dezenas() {
        let mut tela = TelaFrequencia {
            dezenas: 10,
            base: 6,
            ..TelaFrequencia::default()
        };
        assert_eq!(tela.dezenas_por_jogo(), 6);
        tela.base = 20;
        assert_eq!(tela.dezenas_por_jogo(), 10);
    }

    /// Desenha a tela sem janela e devolve o centro de cada controle, pelo nome.
    fn quadro(
        ctx: &egui::Context,
        tela: &mut TelaFrequencia,
        eventos: Vec<egui::Event>,
    ) -> Vec<(String, egui::Role, egui::Pos2)> {
        let entrada = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 560.0))),
            events: eventos,
            ..Default::default()
        };
        let sorteios = carregar();
        let saida = ctx.run_ui(entrada, |ui| tela.mostrar(ui, &sorteios));
        let nos = saida.platform_output.accesskit_update.map_or_else(Vec::new, |a| a.nodes);
        nos.iter()
            .filter_map(|(_, no)| {
                let area = no.bounds()?;
                let nome = no.label().or_else(|| no.value()).unwrap_or_default();
                let centro = egui::pos2(
                    ((area.x0 + area.x1) / 2.0) as f32,
                    ((area.y0 + area.y1) / 2.0) as f32,
                );
                Some((nome.to_string(), no.role(), centro))
            })
            .collect()
    }

    fn clicar(ctx: &egui::Context, tela: &mut TelaFrequencia, ponto: egui::Pos2) {
        let botao = |pressed| egui::Event::PointerButton {
            pos: ponto,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        quadro(ctx, tela, vec![egui::Event::PointerMoved(ponto)]);
        quadro(ctx, tela, vec![botao(true)]);
        quadro(ctx, tela, vec![botao(false)]);
        quadro(ctx, tela, Vec::new());
    }

    fn botao(ctx: &egui::Context, tela: &mut TelaFrequencia, nome: &str) -> egui::Pos2 {
        let nos = quadro(ctx, tela, Vec::new());
        nos.iter().find(|n| n.0 == nome).unwrap_or_else(|| panic!("sem {nome}")).2
    }

    #[test]
    fn digitar_a_quantidade_so_muda_a_unidade_em_uso() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut tela = TelaFrequencia {
            dezenas: 10,
            ..TelaFrequencia::default()
        };
        quadro(&ctx, &mut tela, Vec::new());
        let semanas = botao(&ctx, &mut tela, "Semanas");
        clicar(&ctx, &mut tela, semanas);
        tela.gerar(&carregar());

        // O primeiro campo numérico da coluna da esquerda é o do período.
        let campo = quadro(&ctx, &mut tela, Vec::new())
            .into_iter()
            .filter(|n| n.1 == egui::Role::SpinButton && n.2.x < 500.0)
            .map(|n| n.2)
            .next()
            .expect("campo da quantidade");
        clicar(&ctx, &mut tela, campo);
        for tecla in ["1", "2"] {
            quadro(&ctx, &mut tela, vec![egui::Event::Text(tecla.into())]);
        }
        assert_eq!(tela.semanas, 12);
        assert!(tela.gerados.is_none(), "mudar o período apaga os jogos");

        // Troca de unidade ainda com o campo em edição.
        let meses = botao(&ctx, &mut tela, "Meses");
        clicar(&ctx, &mut tela, meses);
        assert_eq!(tela.unidade, Some(Unidade::Meses));
        assert_eq!((tela.semanas, tela.meses, tela.anos), (12, 6, 1));
        assert_eq!((tela.base, tela.dezenas, tela.quantidade), (15, 10, 1));
    }

    #[test]
    fn periodo_muda_os_concursos_analisados() {
        let mut tela = TelaFrequencia::default();
        let sorteios = carregar();
        let total = sorteios.len();
        assert_eq!(tela.concursos(&sorteios), total);
        tela.unidade = Some(Unidade::Anos);
        let um_ano = tela.concursos(&sorteios);
        assert!(um_ano > 0 && um_ano < total);
        tela.anos = 100;
        assert_eq!(tela.concursos(&sorteios), total);
        tela.unidade = None;
        tela.periodo = Some(50);
        assert_eq!(tela.concursos(&sorteios), 50);
    }

    #[test]
    fn calcula_custo_e_cobertura_ao_gerar() {
        let mut tela = TelaFrequencia {
            base: 7,
            dezenas: 7,
            quantidade: 3,
            ..TelaFrequencia::default()
        };
        tela.gerar(&carregar());
        let gerados = tela.gerados.unwrap();
        // Base de 7 e jogo de 7: só existe um jogo possível.
        assert_eq!(gerados.jogos.len(), 1);
        assert_eq!(gerados.pedidos, 3);
        assert_eq!(gerados.custo, 42);
        assert_eq!(gerados.cobertas, 7);
    }
}
