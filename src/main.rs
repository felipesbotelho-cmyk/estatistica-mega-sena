// Sem janela de prompt de comando no Windows.
#![windows_subsystem = "windows"]

mod calculo;
mod formato;
mod frequencia;
mod historico;
mod periodo;
mod tela_frequencia;
mod tela_historico;

use calculo::{calcular, prob_acertos, Aposta, Resultado};
use calculo::{MAX_DEZENAS, MIN_DEZENAS, PRECO_APOSTA_SIMPLES};
use eframe::egui::{self, Align, Align2, Color32, FontId, Frame, Layout, RichText, Sense, Stroke};
use formato::{milhares, plural, porcentagem, reais, um_em};
use tela_frequencia::TelaFrequencia;
use tela_historico::TelaHistorico;

const AZUL: Color32 = Color32::from_rgb(0x1D, 0x5F, 0xBF);
const AZUL_CLARO: Color32 = Color32::from_rgb(0xE4, 0xEE, 0xFB);
const FUNDO: Color32 = Color32::from_rgb(0xF3, 0xF5, 0xF9);
const BORDA: Color32 = Color32::from_rgb(0xDB, 0xE2, 0xEC);
const TEXTO: Color32 = Color32::from_rgb(0x1B, 0x26, 0x38);
const TEXTO_SUAVE: Color32 = Color32::from_rgb(0x58, 0x65, 0x78);
const ERRO: Color32 = Color32::from_rgb(0xB4, 0x23, 0x18);

fn main() -> eframe::Result {
    let opcoes = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Estatística Mega Sena")
            .with_inner_size([1040.0, 700.0])
            .with_min_inner_size([1000.0, 560.0])
            .with_icon(icone()),
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        "estatistica-mega-sena",
        opcoes,
        Box::new(|cc| {
            configurar_visual(&cc.egui_ctx);
            Ok(Box::new(App::default()))
        }),
    )
}

#[derive(Clone, Copy, PartialEq)]
enum Tela {
    Calculadora,
    Historico,
    Frequencia,
}

struct App {
    tela: Tela,
    historico: TelaHistorico,
    frequencia: TelaFrequencia,
    dezenas: u64,
    quantidade: u64,
    apostas: Vec<Aposta>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            tela: Tela::Calculadora,
            historico: TelaHistorico::default(),
            frequencia: TelaFrequencia::default(),
            dezenas: MIN_DEZENAS,
            quantidade: 1,
            apostas: Vec::new(),
        }
    }
}

impl App {
    /// Inclui os jogos escolhidos, somando aos que já existem do mesmo tipo.
    fn adicionar(&mut self) {
        if let Some(a) = self.apostas.iter_mut().find(|a| a.dezenas == self.dezenas) {
            a.quantidade = a.quantidade.saturating_add(self.quantidade);
        } else if let Ok(nova) = Aposta::nova(self.quantidade, self.dezenas) {
            self.apostas.push(nova);
            self.apostas.sort_by_key(|a| a.dezenas);
        }
    }

    fn montar_jogos(&mut self, ui: &mut egui::Ui) {
        cartao().show(ui, |ui| {
            ui.set_width(ui.available_width());
            titulo(ui, "Novo jogo");
            ui.label("Quantas dezenas em cada jogo?");
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                for n in MIN_DEZENAS..=MAX_DEZENAS {
                    if bolinha(ui, n, n == self.dezenas).clicked() {
                        self.dezenas = n;
                    }
                }
            });
            ui.add_space(10.0);
            ui.label("Quantos jogos desse tipo?");
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.add_sized([34.0, 34.0], egui::Button::new("−")).clicked() {
                    self.quantidade = self.quantidade.saturating_sub(1).max(1);
                }
                ui.add_sized(
                    [110.0, 34.0],
                    egui::DragValue::new(&mut self.quantidade)
                        .range(1..=calculo::total_de_sorteios()),
                );
                if ui.add_sized([34.0, 34.0], egui::Button::new("+")).clicked() {
                    self.quantidade = (self.quantidade + 1).min(calculo::total_de_sorteios());
                }
            });
            ui.add_space(6.0);
            let preco = calculo::combinacoes(self.dezenas, 6) * PRECO_APOSTA_SIMPLES;
            suave(ui, &format!("Cada jogo de {} dezenas custa {}", self.dezenas, reais(preco)));
            ui.add_space(8.0);
            let botao = egui::Button::new(RichText::new("Adicionar").color(Color32::WHITE).strong())
                .fill(AZUL);
            if ui.add_sized([ui.available_width(), 40.0], botao).clicked() {
                self.adicionar();
            }
        });

        ui.add_space(12.0);
        cartao().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                titulo(ui, "Meus jogos");
                if !self.apostas.is_empty() {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("Limpar tudo").clicked() {
                            self.apostas.clear();
                        }
                    });
                }
            });
            if self.apostas.is_empty() {
                suave(ui, "Nenhum jogo ainda. Escolha acima e clique em Adicionar.");
            }
            let mut remover = None;
            for (i, a) in self.apostas.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(format!(
                        "{} de {} dezenas",
                        plural(a.quantidade, "jogo", "jogos"),
                        a.dezenas
                    ));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("Remover").clicked() {
                            remover = Some(i);
                        }
                    });
                });
            }
            if let Some(i) = remover {
                self.apostas.remove(i);
            }
        });
    }

    fn mostrar_resultado(&self, ui: &mut egui::Ui) {
        if self.apostas.is_empty() {
            cartao().show(ui, |ui| {
                ui.set_width(ui.available_width());
                titulo(ui, "Suas chances");
                suave(ui, "Adicione pelo menos um jogo para ver as chances de ganhar.");
            });
            return;
        }
        match calcular(&self.apostas) {
            Ok(r) => self.mostrar_chances(ui, &r),
            Err(erro) => {
                cartao().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    titulo(ui, "Não foi possível calcular");
                    ui.label(RichText::new(format!("Erro: {erro}.")).color(ERRO));
                });
            }
        }
    }

    fn mostrar_chances(&self, ui: &mut egui::Ui, r: &Resultado) {
        cartao().show(ui, |ui| {
            ui.set_width(ui.available_width());
            titulo(ui, "Suas chances em um concurso");
            premio(ui, "Sena", r.sena, true);
            premio(ui, "Quina ou melhor", r.quina_ou_mais, false);
            premio(ui, "Quadra ou melhor", r.quadra_ou_mais, false);
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("Custo: {}", reais(r.custo))).strong());
                suave(
                    ui,
                    &format!(
                        "{}, {}",
                        plural(r.total_jogos, "jogo", "jogos"),
                        plural(r.total_combinacoes, "aposta simples", "apostas simples")
                    ),
                );
            });
        });

        ui.add_space(12.0);
        cartao().show(ui, |ui| {
            ui.set_width(ui.available_width());
            titulo(ui, "Chance de cada jogo (1 em ...)");
            egui::Grid::new("por_tipo")
                .num_columns(4)
                .striped(true)
                .min_col_width((ui.available_width() - 48.0) / 4.0)
                .spacing([16.0, 8.0])
                .show(ui, |ui| {
                    for cabecalho in ["Dezenas", "Sena", "Quina", "Quadra"] {
                        ui.label(RichText::new(cabecalho).color(TEXTO_SUAVE));
                    }
                    ui.end_row();
                    for a in &self.apostas {
                        ui.label(milhares(a.dezenas));
                        for acertos in [6, 5, 4] {
                            ui.label(um_em(prob_acertos(a.dezenas, acertos)));
                        }
                        ui.end_row();
                    }
                });
        });

        if r.total_jogos > 1 {
            ui.add_space(8.0);
            suave(
                ui,
                "A chance da sena supõe que os jogos não repetem combinações. \
                 Quina e quadra do conjunto são estimativas para jogos aleatórios.",
            );
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(Frame::new().fill(FUNDO))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                Frame::new()
                    .fill(AZUL)
                    .inner_margin(egui::Margin::symmetric(24, 16))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("Estatística Mega Sena")
                                    .size(24.0)
                                    .strong()
                                    .color(Color32::WHITE),
                            );
                            ui.add_space(24.0);
                            for (tela, nome) in [
                                (Tela::Calculadora, "Calculadora"),
                                (Tela::Historico, "Resultados anteriores"),
                                (Tela::Frequencia, "Mais sorteados"),
                            ] {
                                if aba(ui, nome, self.tela == tela).clicked() {
                                    self.tela = tela;
                                }
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let versao = concat!("versão ", env!("CARGO_PKG_VERSION"));
                                ui.label(RichText::new(versao).color(Color32::WHITE));
                            });
                        });
                    });
                if self.tela != Tela::Calculadora {
                    Frame::new().inner_margin(20).show(ui, |ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(12.0, 8.0);
                        if self.tela == Tela::Historico {
                            self.historico.mostrar(ui);
                        } else {
                            self.frequencia.mostrar(ui);
                        }
                    });
                    return;
                }
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        Frame::new().inner_margin(20).show(ui, |ui| {
                            ui.spacing_mut().item_spacing = egui::vec2(16.0, 6.0);
                            ui.columns(2, |colunas| {
                                self.montar_jogos(&mut colunas[0]);
                                self.mostrar_resultado(&mut colunas[1]);
                            });
                        });
                    });
            });
    }
}

/// Botão do topo que troca de tela.
fn aba(ui: &mut egui::Ui, nome: &str, ativa: bool) -> egui::Response {
    let (fundo, texto) = if ativa {
        (Color32::WHITE, AZUL)
    } else {
        (AZUL, Color32::WHITE)
    };
    ui.add(egui::Button::new(RichText::new(nome).color(texto)).fill(fundo))
}

fn cartao() -> Frame {
    Frame::new()
        .fill(Color32::WHITE)
        .stroke(Stroke::new(1.0, BORDA))
        .corner_radius(10)
        .inner_margin(16)
}

fn titulo(ui: &mut egui::Ui, texto: &str) {
    ui.label(RichText::new(texto).size(18.0).strong());
    ui.add_space(4.0);
}

fn suave(ui: &mut egui::Ui, texto: &str) {
    ui.label(RichText::new(texto).size(13.0).color(TEXTO_SUAVE));
}

/// Botão redondo com o número de dezenas, como as bolinhas do sorteio.
fn bolinha(ui: &mut egui::Ui, numero: u64, escolhida: bool) -> egui::Response {
    let (area, resposta) = ui.allocate_exact_size(egui::vec2(40.0, 40.0), Sense::click());
    let destaque = resposta.hovered() || resposta.has_focus();
    let (fundo, texto) = if escolhida {
        (AZUL, Color32::WHITE)
    } else {
        (AZUL_CLARO, TEXTO)
    };
    let borda = if destaque { TEXTO } else { fundo };
    ui.painter()
        .circle(area.center(), 18.0, fundo, Stroke::new(2.0, borda));
    ui.painter().text(
        area.center(),
        Align2::CENTER_CENTER,
        numero,
        FontId::proportional(16.0),
        texto,
    );
    resposta.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn premio(ui: &mut egui::Ui, nome: &str, p: f64, principal: bool) {
    let (fundo, cor, tamanho) = if principal {
        (AZUL, Color32::WHITE, 28.0)
    } else {
        (AZUL_CLARO, TEXTO, 20.0)
    };
    Frame::new()
        .fill(fundo)
        .corner_radius(8)
        .inner_margin(egui::Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(nome).color(cor));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new(porcentagem(p)).color(cor));
                });
            });
            ui.label(
                RichText::new(format!("1 em {}", um_em(p)))
                    .size(tamanho)
                    .strong()
                    .color(cor),
            );
        });
}

fn configurar_visual(ctx: &egui::Context) {
    // Usa a fonte padrão do Windows; se não existir, fica a fonte embutida.
    if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\segoeui.ttf") {
        let mut fontes = egui::FontDefinitions::default();
        fontes
            .font_data
            .insert("segoe".into(), egui::FontData::from_owned(bytes).into());
        fontes
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, "segoe".into());
        ctx.set_fonts(fontes);
    }
    ctx.set_theme(egui::Theme::Light);
    ctx.all_styles_mut(|estilo| {
        for (tipo, fonte) in estilo.text_styles.iter_mut() {
            if matches!(tipo, egui::TextStyle::Body | egui::TextStyle::Button) {
                fonte.size = 15.0;
            }
        }
        estilo.spacing.button_padding = egui::vec2(10.0, 5.0);
        estilo.visuals.override_text_color = Some(TEXTO);
        estilo.visuals.selection.bg_fill = AZUL_CLARO;
    });
}

/// Ícone da janela: uma bolinha azul.
fn icone() -> egui::IconData {
    const LADO: u32 = 64;
    let centro = (LADO as f32 - 1.0) / 2.0;
    let mut rgba = Vec::with_capacity((LADO * LADO * 4) as usize);
    for y in 0..LADO {
        for x in 0..LADO {
            let distancia = (x as f32 - centro).hypot(y as f32 - centro);
            let alfa = ((centro - distancia).clamp(0.0, 1.0) * 255.0) as u8;
            let cor = if distancia < 14.0 { Color32::WHITE } else { AZUL };
            rgba.extend([cor.r(), cor.g(), cor.b(), alfa]);
        }
    }
    egui::IconData {
        rgba,
        width: LADO,
        height: LADO,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn soma_jogos_do_mesmo_tipo_e_ordena() {
        let mut app = App { dezenas: 7, quantidade: 2, ..App::default() };
        app.adicionar();
        app.dezenas = 6;
        app.adicionar();
        app.dezenas = 7;
        app.quantidade = 3;
        app.adicionar();
        assert_eq!(
            app.apostas,
            [Aposta::nova(2, 6).unwrap(), Aposta::nova(5, 7).unwrap()]
        );
    }
}