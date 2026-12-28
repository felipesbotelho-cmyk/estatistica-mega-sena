//! Tela de consulta aos resultados anteriores.

use crate::formato::{centavos, milhares, plural};
use crate::historico::{carregar, filtrar, ler_dezenas, Faixa, Sorteio};
use crate::{cartao, suave, titulo, AZUL, AZUL_CLARO, BORDA, ERRO, TEXTO, TEXTO_SUAVE};
use eframe::egui::{self, Align, Align2, Color32, FontId, Layout, Pos2, Rect, RichText, Stroke};

const ALTURA_LINHA: f32 = 46.0;
/// Nome e início de cada coluna, a partir da esquerda da tabela.
const COLUNAS: [(&str, f32); 7] = [
    ("Concurso", 0.0),
    ("Data", 80.0),
    ("Dezenas", 175.0),
    ("Sena", 385.0),
    ("Quina", 545.0),
    ("Quadra", 670.0),
    ("Cidades da sena", 812.0),
];

pub struct TelaHistorico {
    sorteios: Vec<Sorteio>,
    consulta: String,
    dezenas: String,
}

impl Default for TelaHistorico {
    fn default() -> Self {
        Self {
            sorteios: carregar(),
            consulta: String::new(),
            dezenas: String::new(),
        }
    }
}

impl TelaHistorico {
    pub fn mostrar(&mut self, ui: &mut egui::Ui) {
        cartao().show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            ui.horizontal(|ui| {
                titulo(ui, "Resultados anteriores");
                if let Some(ultimo) = self.sorteios.first() {
                    suave(
                        ui,
                        &format!(
                            "Fonte: Caixa, até o concurso {} ({})",
                            ultimo.concurso, ultimo.data
                        ),
                    );
                }
            });
            self.mostrar_filtros(ui);

            let resultado = ler_dezenas(&self.dezenas).and_then(|dezenas| {
                filtrar(&self.sorteios, &self.consulta, &dezenas).map(|s| (s, dezenas))
            });
            match resultado {
                Err(erro) => {
                    ui.label(RichText::new(format!("Erro: {erro}.")).color(ERRO));
                }
                Ok((achados, _)) if achados.is_empty() => {
                    suave(ui, "Nenhum sorteio encontrado com esses filtros.");
                }
                Ok((achados, dezenas)) => {
                    suave(ui, &plural(achados.len() as u64, "sorteio", "sorteios"));
                    tabela(ui, &achados, &dezenas);
                }
            }
        });
    }

    fn mostrar_filtros(&mut self, ui: &mut egui::Ui) {
        ui.spacing_mut().interact_size.y = 32.0;
        ui.horizontal(|ui| {
            for (rotulo, dica, valor) in [
                ("Concurso ou data", "3099 ou 12/2026", &mut self.consulta),
                ("Dezenas sorteadas", "5 10 12", &mut self.dezenas),
            ] {
                let rotulo = ui.label(rotulo);
                ui.add(
                    egui::TextEdit::singleline(valor)
                        .hint_text(dica)
                        .desired_width(160.0)
                        .background_color(AZUL_CLARO)
                        .margin(egui::Margin::symmetric(8, 6)),
                )
                .labelled_by(rotulo.id);
            }
            if ui.button("Limpar").clicked() {
                self.consulta.clear();
                self.dezenas.clear();
            }
        });
    }
}

fn tabela(ui: &mut egui::Ui, sorteios: &[&Sorteio], destaque: &[u8]) {
    let largura = ui.available_width();
    let (area, _) = ui.allocate_exact_size(egui::vec2(largura, 24.0), egui::Sense::hover());
    for (nome, x) in COLUNAS {
        escrever(ui, area.left_center() + egui::vec2(x, 0.0), nome, 13.0, TEXTO_SUAVE);
    }
    ui.painter()
        .hline(area.x_range(), area.bottom(), Stroke::new(1.0, BORDA));

    ui.spacing_mut().item_spacing.y = 0.0;
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show_rows(ui, ALTURA_LINHA, sorteios.len(), |ui, linhas| {
            for s in &sorteios[linhas] {
                linha(ui, s, destaque);
            }
        });
}

fn linha(ui: &mut egui::Ui, s: &Sorteio, destaque: &[u8]) {
    let tamanho = egui::vec2(ui.available_width(), ALTURA_LINHA);
    let (area, _) = ui.allocate_exact_size(tamanho, egui::Sense::hover());
    let coluna = |i: usize| area.left_center() + egui::vec2(COLUNAS[i].1, 0.0);

    escrever(ui, coluna(0), &s.concurso.to_string(), 15.0, TEXTO);
    escrever(ui, coluna(1), s.data, 15.0, TEXTO);
    for (i, d) in s.dezenas.iter().enumerate() {
        let centro = coluna(2) + egui::vec2(14.0 + i as f32 * 32.0, 0.0);
        let (fundo, cor) = if destaque.contains(d) {
            (AZUL, Color32::WHITE)
        } else {
            (AZUL_CLARO, TEXTO)
        };
        ui.painter().circle_filled(centro, 14.0, fundo);
        ui.painter().text(
            centro,
            Align2::CENTER_CENTER,
            format!("{d:02}"),
            FontId::proportional(14.0),
            cor,
        );
    }
    faixa(ui, coluna(3), s.sena, "Acumulou");
    faixa(ui, coluna(4), s.quina, "Sem ganhador");
    faixa(ui, coluna(5), s.quadra, "Sem ganhador");

    // Textos longos são cortados e aparecem inteiros ao passar o mouse.
    let cidades = Rect::from_min_max(
        egui::pos2(area.left() + COLUNAS[6].1, area.top()),
        egui::pos2(area.right() - 12.0, area.bottom()),
    );
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(cidades)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| ui.add(egui::Label::new(RichText::new(s.cidades).size(13.0)).truncate()),
    );
    ui.painter()
        .hline(area.x_range(), area.bottom(), Stroke::new(1.0, BORDA));
}

fn faixa(ui: &egui::Ui, posicao: Pos2, f: Faixa, sem_ganhador: &str) {
    if f.ganhadores == 0 {
        escrever(ui, posicao, sem_ganhador, 14.0, TEXTO_SUAVE);
        return;
    }
    let quantidade = if f.ganhadores == 1 {
        "1 ganhador".to_string()
    } else {
        format!("{} ganhadores", milhares(f.ganhadores))
    };
    escrever(ui, posicao - egui::vec2(0.0, 9.0), &quantidade, 14.0, TEXTO);
    let premio = centavos(f.premio_centavos);
    escrever(ui, posicao + egui::vec2(0.0, 9.0), &premio, 13.0, TEXTO_SUAVE);
}

fn escrever(ui: &egui::Ui, posicao: Pos2, texto: &str, tamanho: f32, cor: Color32) {
    ui.painter()
        .text(posicao, Align2::LEFT_CENTER, texto, FontId::proportional(tamanho), cor);
}
