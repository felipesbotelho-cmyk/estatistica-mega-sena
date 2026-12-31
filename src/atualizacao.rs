//! Busca na Caixa os concursos que saíram depois do histórico embutido.
//!
//! Só os concursos novos vão para um arquivo na pasta do usuário, no mesmo
//! formato de `dados/megasena.tsv`. A rede (`baixar`) fica separada da
//! validação e da junção, que são testadas sem internet.

use std::io;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

use crate::historico::{interpretar, Faixa, Sorteio};
use crate::periodo::Data;

const ENDERECO: &str = "https://servicebus3.caixa.gov.br/portaldeloterias/api/megasena";
/// Cada resposta tem poucos KB; acima disto não é o que se espera.
const TAMANHO_MAXIMO: usize = 1_000_000;
/// Impede que o `curl` abra uma janela de prompt de comando.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Situação da atualização, mostrada na tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Estado {
    Buscando,
    EmDia,
    /// A Caixa ainda não terminou de publicar este concurso.
    Incompleto(u32),
    Falhou,
}

/// Arquivo dos concursos novos, em `%LOCALAPPDATA%\estatistica-mega-sena\`.
pub fn caminho_local() -> Option<PathBuf> {
    let pasta = std::env::var_os("LOCALAPPDATA")?;
    Some(Path::new(&pasta).join("estatistica-mega-sena").join("megasena-novos.tsv"))
}

/// Se o sorteio pode vir logo depois de um feito na data `anterior`.
fn coerente(s: &Sorteio, anterior: &str) -> bool {
    let formato = s.data.len() == 10
        && s.data.bytes().enumerate().all(|(i, b)| match i {
            2 | 5 => b == b'/',
            _ => b.is_ascii_digit(),
        });
    let em_ordem = matches!(
        (Data::ler(&s.data), Data::ler(anterior)),
        (Some(data), Some(antes)) if data >= antes
    );
    // Em ordem crescente, então também não há repetidas.
    let dezenas = s.dezenas.windows(2).all(|d| d[0] < d[1])
        && s.dezenas.iter().all(|d| (1..=60).contains(d));
    formato && em_ordem && dezenas
}

/// Soma ao histórico (do mais recente para o mais antigo) o arquivo local.
///
/// Concursos que o histórico já tem são ignorados. Na primeira linha inválida
/// ou fora de sequência, ela e as seguintes são descartadas.
pub fn juntar_local(sorteios: &mut Vec<Sorteio>, conteudo: &[u8]) {
    let Some(ultimo) = sorteios.first() else {
        return;
    };
    let (embutido, mut numero, mut data) = (ultimo.concurso, ultimo.concurso, ultimo.data.clone());
    let mut novos = Vec::new();
    for linha in conteudo.split(|&b| b == b'\n').filter(|l| !l.is_empty()) {
        let Some(s) = std::str::from_utf8(linha)
            .ok()
            .and_then(|l| interpretar(l.trim_end_matches('\r')))
        else {
            break;
        };
        if s.concurso <= embutido {
            continue;
        }
        if Some(s.concurso) != numero.checked_add(1) || !coerente(&s, &data) {
            break;
        }
        (numero, data) = (s.concurso, s.data.clone());
        novos.push(s);
    }
    novos.reverse();
    sorteios.splice(0..0, novos);
}

/// Grava os concursos posteriores ao `embutido`, do mais antigo ao mais recente.
///
/// Escreve em um arquivo temporário e renomeia, para nunca deixar um pela metade.
pub fn gravar(caminho: &Path, sorteios: &[Sorteio], embutido: u32) -> io::Result<()> {
    let texto: String = sorteios
        .iter()
        .rev()
        .filter(|s| s.concurso > embutido)
        .map(|s| s.linha() + "\n")
        .collect();
    if let Some(pasta) = caminho.parent() {
        std::fs::create_dir_all(pasta)?;
    }
    let temporario = caminho.with_extension(format!("{}.tmp", std::process::id()));
    let resultado = std::fs::write(&temporario, texto)
        .and_then(|()| std::fs::rename(&temporario, caminho));
    if resultado.is_err() {
        let _ = std::fs::remove_file(&temporario);
    }
    resultado
}

/// Lê a resposta da Caixa, se for mesmo da Mega-Sena.
fn resposta(json: &str) -> Option<Value> {
    let v: Value = serde_json::from_str(json).ok()?;
    (v["tipoJogo"].as_str() == Some("MEGA_SENA")).then_some(v)
}

/// Converte e valida a resposta do concurso `numero`.
///
/// `anterior` é a data do concurso precedente. `Err` é resposta inválida;
/// `Ok(None)` é resultado parcial, ainda sem os ganhadores da quadra.
pub fn converter(json: &str, numero: u32, anterior: &str) -> Result<Option<Sorteio>, ()> {
    let v = resposta(json).ok_or(())?;
    if v["numero"].as_u64() != Some(u64::from(numero)) {
        return Err(());
    }
    let lista = v["listaDezenas"].as_array().ok_or(())?;
    if lista.len() != 6 {
        return Err(());
    }
    let mut dezenas = [0u8; 6];
    for (dezena, valor) in dezenas.iter_mut().zip(lista) {
        *dezena = valor.as_str().and_then(|t| t.parse().ok()).ok_or(())?;
    }
    dezenas.sort_unstable();

    let vazia = Faixa { ganhadores: 0, premio_centavos: 0 };
    let mut sorteio = Sorteio {
        concurso: numero,
        data: v["dataApuracao"].as_str().ok_or(())?.to_string(),
        dezenas,
        sena: vazia,
        quina: vazia,
        quadra: vazia,
        cidades: cidades(&v["listaMunicipioUFGanhadores"]),
    };
    if !coerente(&sorteio, anterior) {
        return Err(());
    }

    let rateio = v["listaRateioPremio"].as_array().map_or(&[][..], Vec::as_slice);
    let faixa = |n: u64| -> Result<Option<Faixa>, ()> {
        let Some(item) = rateio.iter().find(|i| i["faixa"].as_u64() == Some(n)) else {
            return Ok(None);
        };
        let ganhadores = item["numeroDeGanhadores"].as_u64().ok_or(())?;
        let reais = item["valorPremio"].as_f64().ok_or(())?;
        if !(0.0..1e13).contains(&reais) {
            return Err(());
        }
        let premio_centavos = (reais * 100.0).round() as u64;
        Ok(Some(Faixa { ganhadores, premio_centavos }))
    };
    let (Some(sena), Some(quina), Some(quadra)) = (faixa(1)?, faixa(2)?, faixa(3)?) else {
        return Ok(None);
    };
    if quadra.ganhadores == 0 {
        return Ok(None);
    }
    (sorteio.sena, sorteio.quina, sorteio.quadra) = (sena, quina, quadra);
    Ok(Some(sorteio))
}

/// "CIDADE/UF; CANAL ELETRONICO", como no arquivo do histórico.
fn cidades(lista: &Value) -> String {
    // Tira tabulações e quebras de linha, que estragariam o arquivo.
    let limpar = |v: &Value| {
        v.as_str()
            .unwrap_or_default()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .replace(char::is_control, "")
    };
    lista
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| {
            let (nome, uf) = (limpar(&item["municipio"]), limpar(&item["uf"]));
            match (nome.as_str(), uf.as_str()) {
                ("", "" | "--") => None,
                (_, "" | "--") => Some(nome),
                ("", _) => Some(uf),
                _ => Some(format!("{nome}/{uf}")),
            }
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// Busca os concursos depois de `ultimo`, em ordem, até o mais recente.
///
/// `buscar` recebe o número do concurso, ou `None` para o último. `guardar` é
/// chamado a cada concurso validado, com todos os validados até ali. Devolve
/// esses concursos (do mais antigo ao mais recente) e como terminou; numa falha
/// no meio, os já validados são mantidos.
pub fn buscar_novos(
    ultimo: &Sorteio,
    mut buscar: impl FnMut(Option<u32>) -> Option<String>,
    mut guardar: impl FnMut(&[Sorteio]),
) -> (Vec<Sorteio>, Estado) {
    let mut novos = Vec::new();
    let Some(recente) = buscar(None)
        .and_then(|json| resposta(&json))
        .and_then(|v| u32::try_from(v["numero"].as_u64()?).ok())
    else {
        return (novos, Estado::Falhou);
    };

    let mut data = ultimo.data.clone();
    // O fim vem do último concurso: pedir um que não existe dá erro na Caixa.
    for numero in (ultimo.concurso..recente).map(|n| n + 1) {
        match buscar(Some(numero)).ok_or(()).and_then(|json| converter(&json, numero, &data)) {
            Ok(Some(s)) => {
                data = s.data.clone();
                novos.push(s);
                guardar(&novos);
            }
            Ok(None) => return (novos, Estado::Incompleto(numero)),
            Err(()) => return (novos, Estado::Falhou),
        }
    }
    (novos, Estado::EmDia)
}

/// Baixa o JSON de um concurso com o `curl` que vem no Windows.
pub fn baixar(numero: Option<u32>) -> Option<String> {
    let windows = std::env::var_os("SystemRoot")?;
    let url = match numero {
        Some(n) => format!("{ENDERECO}/{n}"),
        None => ENDERECO.to_string(),
    };
    let saida = Command::new(Path::new(&windows).join(r"System32\curl.exe"))
        // `-q` precisa vir primeiro: ignora um .curlrc do usuário.
        .args(["-q", "--silent", "--fail", "--proto", "=https", "-m", "20"])
        .args(["--max-filesize", &TAMANHO_MAXIMO.to_string()])
        .arg(url)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    if !saida.status.success() || saida.stdout.len() > TAMANHO_MAXIMO {
        return None;
    }
    String::from_utf8(saida.stdout).ok()
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::historico::carregar;
    use serde_json::json;

    const TSV: &str = include_str!("../dados/megasena.tsv");
    const JSON_3099: &str = include_str!("../tests/dados/concurso-3099.json");
    const JSON_2955: &str = include_str!("../tests/dados/concurso-2955.json");

    fn linha_do_tsv(concurso: u32) -> &'static str {
        TSV.lines().nth(concurso as usize - 1).unwrap()
    }

    /// Histórico que termina no concurso `ultimo`.
    fn ate(ultimo: u32) -> Vec<Sorteio> {
        carregar().into_iter().filter(|s| s.concurso <= ultimo).collect()
    }

    /// Resposta no formato da Caixa, montada a partir de um sorteio.
    fn simular(s: &Sorteio) -> Value {
        let faixa = |n: u64, f: Faixa| {
            json!({
                "faixa": n,
                "numeroDeGanhadores": f.ganhadores,
                "valorPremio": f.premio_centavos as f64 / 100.0,
            })
        };
        let cidades: Vec<Value> = s
            .cidades
            .split("; ")
            .filter(|c| !c.is_empty())
            .map(|c| {
                let (municipio, uf) = c.split_once('/').unwrap_or((c, "--"));
                json!({ "municipio": municipio, "uf": uf })
            })
            .collect();
        json!({
            "tipoJogo": "MEGA_SENA",
            "numero": s.concurso,
            "dataApuracao": s.data,
            "listaDezenas": s.dezenas.map(|d| format!("{d:02}")),
            "listaRateioPremio": [faixa(3, s.quadra), faixa(1, s.sena), faixa(2, s.quina)],
            "listaMunicipioUFGanhadores": cidades,
        })
    }

    /// Fonte simulada com o histórico inteiro.
    fn fonte(todos: &[Sorteio]) -> impl Fn(Option<u32>) -> Option<String> + '_ {
        move |numero| {
            let s = match numero {
                None => todos.first()?,
                Some(n) => todos.iter().find(|s| s.concurso == n)?,
            };
            Some(simular(s).to_string())
        }
    }

    #[test]
    fn respostas_reais_viram_as_linhas_do_historico() {
        for (json, numero) in [(JSON_3099, 3099), (JSON_2955, 2955)] {
            let anterior = &ate(numero - 1)[0].data;
            let s = converter(json, numero, anterior).unwrap().unwrap();
            assert_eq!(s.linha(), linha_do_tsv(numero));
        }
    }

    #[test]
    fn recusa_resposta_invalida() {
        let base: Value = serde_json::from_str(JSON_3099).unwrap();
        let com = |campo: &str, valor: Value| {
            let mut v = base.clone();
            v[campo] = valor;
            converter(&v.to_string(), 3099, "13/12/2026")
        };
        assert_eq!(converter(JSON_3099, 3100, "13/12/2026"), Err(()));
        assert_eq!(converter(JSON_3099, 3099, "16/12/2026"), Err(()));
        assert_eq!(converter("<html>erro</html>", 3099, "13/12/2026"), Err(()));
        assert_eq!(converter("", 3099, "13/12/2026"), Err(()));
        assert_eq!(com("tipoJogo", json!("QUINA")), Err(()));
        for data in ["31/11/2026", "1/1/2027", "+1/12/2026", "", "15-12-2026"] {
            assert_eq!(com("dataApuracao", json!(data)), Err(()), "{data}");
        }
        for dezenas in [
            json!(["01", "02", "03", "04", "05"]),
            json!(["01", "02", "03", "04", "05", "05"]),
            json!(["00", "02", "03", "04", "05", "06"]),
            json!(["01", "02", "03", "04", "05", "61"]),
            json!(["01", "02", "03", "04", "05", "x"]),
        ] {
            assert_eq!(com("listaDezenas", dezenas.clone()), Err(()), "{dezenas}");
        }
    }

    #[test]
    fn resultado_parcial_nao_entra() {
        let mut v: Value = serde_json::from_str(JSON_3099).unwrap();
        v["listaRateioPremio"][2]["numeroDeGanhadores"] = json!(0);
        assert_eq!(converter(&v.to_string(), 3099, "13/12/2026"), Ok(None));
        v["listaRateioPremio"] = json!([]);
        assert_eq!(converter(&v.to_string(), 3099, "13/12/2026"), Ok(None));

        let (novos, estado) = buscar_novos(&ate(3098)[0], |_| Some(v.to_string()), |_| {});
        assert!(novos.is_empty());
        assert_eq!(estado, Estado::Incompleto(3099));
    }

    #[test]
    fn cidades_ficam_em_uma_linha_so() {
        let lista = json!([
            { "municipio": " SAO\tPAULO ", "uf": "SP" },
            { "municipio": "CANAL\r\nELETRONICO", "uf": "--" },
            { "municipio": "", "uf": "--" },
        ]);
        assert_eq!(cidades(&lista), "SAO PAULO/SP; CANAL ELETRONICO");
        assert_eq!(cidades(&Value::Null), "");
    }

    #[test]
    fn base_cortada_em_3090_recompoe_o_historico() {
        let todos = carregar();
        let mut sorteios = ate(3090);
        let (novos, estado) = buscar_novos(&sorteios[0], fonte(&ate(3099)), |_| {});
        assert_eq!(estado, Estado::EmDia);
        assert_eq!(novos.len(), 9);
        sorteios.splice(0..0, novos.into_iter().rev());
        let linhas: Vec<String> = sorteios.iter().rev().map(Sorteio::linha).collect();
        let esperado: Vec<&str> = TSV.lines().take(3099).collect();
        assert_eq!(linhas, esperado);
        assert_eq!(sorteios[..], todos[todos.len() - 3099..]);
    }

    #[test]
    fn falha_no_meio_guarda_os_ja_validados() {
        let todos = ate(3099);
        let boa = fonte(&todos);
        let base = ate(3090);
        let mut guardados = Vec::new();
        let (novos, estado) = buscar_novos(
            &base[0],
            |n| if n == Some(3095) { None } else { boa(n) },
            |n| guardados = n.to_vec(),
        );
        assert_eq!(estado, Estado::Falhou);
        assert_eq!(novos.last().unwrap().concurso, 3094);
        assert_eq!(guardados, novos);

        let sem_rede = buscar_novos(&base[0], |_| None, |_| {});
        assert_eq!(sem_rede, (vec![], Estado::Falhou));
    }

    #[test]
    fn caixa_em_dia_ou_atrasada_nao_muda_nada() {
        let todos = ate(3099);
        let antiga = ate(3095);
        for caixa in [&antiga, &todos] {
            let resultado = buscar_novos(&todos[0], fonte(caixa), |_| {});
            assert_eq!(resultado, (vec![], Estado::EmDia));
        }
    }

    #[test]
    fn grava_so_os_novos_e_le_de_volta() {
        let pasta = std::env::temp_dir().join(format!("megasena-teste-{}", std::process::id()));
        let caminho = pasta.join("sub").join("novos.tsv");
        let todos = ate(3099);
        gravar(&caminho, &todos, 3096).unwrap();
        // Gravar de novo substitui o arquivo que já existe.
        gravar(&caminho, &todos, 3096).unwrap();
        let conteudo = std::fs::read(&caminho).unwrap();
        let arquivos = std::fs::read_dir(caminho.parent().unwrap()).unwrap().count();
        std::fs::remove_dir_all(&pasta).unwrap();

        assert_eq!(arquivos, 1, "o temporário não pode sobrar");
        let esperado: String = (3097..=3099).map(|n| linha_do_tsv(n).to_string() + "\n").collect();
        assert_eq!(String::from_utf8(conteudo.clone()).unwrap(), esperado);
        let mut sorteios = ate(3096);
        juntar_local(&mut sorteios, &conteudo);
        assert_eq!(sorteios, todos);
    }

    #[test]
    fn arquivo_local_corrompido_e_descartado_a_partir_do_erro() {
        let juntar = |linhas: &[&str]| {
            let mut sorteios = ate(3096);
            juntar_local(&mut sorteios, linhas.join("\n").as_bytes());
            sorteios[0].concurso
        };
        let [a, b, c] = [3097, 3098, 3099].map(linha_do_tsv);
        assert_eq!(juntar(&[a, b, c]), 3099);
        assert_eq!(juntar(&[a, "lixo", c]), 3097);
        assert_eq!(juntar(&[a, c]), 3097, "fora de sequência");
        assert_eq!(juntar(&[b, c]), 3096);
        assert_eq!(juntar(&[a, &b.replace("13/12/2026", "31/02/2026"), c]), 3097);
        assert_eq!(juntar(&[a, &b.replace("13/12/2026", "01/01/2000")]), 3097);
        assert_eq!(juntar(&[a, &b.replace("\t14\t16\t", "\t14\t99\t")]), 3097);
        assert_eq!(juntar(&[a, &b[..20]]), 3097, "linha cortada");
        // O que o programa já traz prevalece sobre o arquivo.
        let falsa = linha_do_tsv(3096).replacen("\t", "\tx", 1);
        assert_eq!(juntar(&[&falsa, a]), 3097);

        let mut sorteios = ate(3096);
        juntar_local(&mut sorteios, &[0xFF, 0xFE, b'\n', 0]);
        assert_eq!(sorteios, ate(3096));
    }
}
