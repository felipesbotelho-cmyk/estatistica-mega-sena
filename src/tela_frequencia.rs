//! Tela das dezenas mais sorteadas e da criação de jogos com elas.

use std::ops::RangeInclusive;

use crate::calculo::{
    combinacoes, total_de_sorteios, MAX_DEZENAS, MIN_DEZENAS, PRECO_APOSTA_SIMPLES,
};
use crate::formato::{milhares, plural, porcentagem, reais, um_em};
use crate::frequencia::{
    combinacoes_cobertas, gerar_jogos, media_esperada, ranking, Contagem, Gerador,
};
use crate::historico::{carregar, Sorteio};
use crate::{cartao, suave, titulo, AZUL, AZUL_CLARO, TEXTO, TEXTO_SUAVE};
use eframe::egui::{self, Align2, Color32, FontId, Frame, Rect, RichText, Sense};

/// Opções do filtro de período; `None` são todos os concursos.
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
    sorteios: Vec<Sorteio>,
    periodo: Option<usize>,
    base: u64,
    dezenas: u64,
    quantidade: u64,
    gerados: Option<Gerados>,
}

impl Default for TelaFrequencia {
    fn default() -> Self {
        Self {
            sorteios: carregar(),
            periodo: None,
            base: 15,
            dezenas: MIN_DEZENAS,
            quantidade: 1,
            gerados: None,
        }
    }
}

impl TelaFrequencia {
    pub fn mostrar(&mut self, ui: &mut egui::Ui) {
        aviso(ui);
        let filtros = self.filtros();
        ui.columns(2, |colunas| {
            rolagem(&mut colunas[0], "ranking", |ui| self.mostrar_ranking(ui));
            rolagem(&mut colunas[1], "jogos", |ui| self.mostrar_jogos(ui));
        });
        // Jogos antigos não valem para filtros novos.
        if self.filtros() != filtros {
            self.gerados = None;
            ui.ctx().request_repaint();
        }
    }

    fn filtros(&self) -> (Option<usize>, u64, u64, u64) {
        (self.periodo, self.base, self.dezenas, self.quantidade)
    }

    fn concursos(&self) -> usize {
        self.periodo.unwrap_or(usize::MAX).min(self.sorteios.len())
    }

    /// Dezenas por jogo em uso. A escolha do usuário é mantida enquanto ele digita a base.
    fn dezenas_por_jogo(&self) -> u64 {
        self.dezenas.min(MAX_DEZENAS.min(self.base))
    }

    fn gerar(&mut self) {
        let base: Vec<u8> = ranking(&self.sorteios, self.concursos())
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

    fn mostrar_ranking(&mut self, ui: &mut egui::Ui) {
        cartao().show(ui, |ui| {
            ui.set_width(ui.available_width());
            titulo(ui, "Dezenas mais sorteadas");
            ui.horizontal_wrapped(|ui| {
                ui.label("Período:");
                for periodo in PERIODOS {
                    let nome = match periodo {
                        None => "Todos".to_string(),
                        Some(n) => format!("Últimos {n}"),
                    };
                    let (fundo, cor) = if periodo == self.periodo {
                        (AZUL, Color32::WHITE)
                    } else {
                        (AZUL_CLARO, TEXTO)
                    };
                    let botao = egui::Button::new(RichText::new(nome).color(cor)).fill(fundo);
                    if ui.add(botao).clicked() {
                        self.periodo = periodo;
                    }
                }
            });

            let concursos = self.concursos();
            let contagens = ranking(&self.sorteios, concursos);
            let media = format!("{:.1}", media_esperada(concursos)).replace('.', ",");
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

    fn mostrar_jogos(&mut self, ui: &mut egui::Ui) {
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
                self.gerar();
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

    #[test]
    fn calcula_custo_e_cobertura_ao_gerar() {
        let mut tela = TelaFrequencia {
            base: 7,
            dezenas: 7,
            quantidade: 3,
            ..TelaFrequencia::default()
        };
        tela.gerar();
        let gerados = tela.gerados.unwrap();
        // Base de 7 e jogo de 7: só existe um jogo possível.
        assert_eq!(gerados.jogos.len(), 1);
        assert_eq!(gerados.pedidos, 3);
        assert_eq!(gerados.custo, 42);
        assert_eq!(gerados.cobertas, 7);
    }
}
