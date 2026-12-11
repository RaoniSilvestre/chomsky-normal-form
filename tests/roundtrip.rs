use chomsky::{parser::parse_glc, simplification::simplify};
use std::{
    fs,
    path::{Path, PathBuf},
};

fn entradas() -> Vec<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("entrada");

    let mut files: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "txt"))
        .collect();

    files.sort();
    files
}

fn temp_path(path: &Path) -> PathBuf {
    std::env::temp_dir().join(format!(
        "chomsky-{}-{}.txt",
        std::process::id(),
        path.file_stem().unwrap().to_string_lossy(),
    ))
}

#[test]
fn simplificacao_roundtrip() {
    let entradas = entradas();

    assert!(!entradas.is_empty(), "nenhum GLC encontrado em entrada/");

    for path in entradas {
        let glc = parse_glc(path.to_string_lossy().into_owned())
            .unwrap_or_else(|e| panic!("falha lendo {}: {e}", path.display()));

        let first = simplify(glc);
        let first_text = first.to_string();

        let temp = temp_path(&path);
        fs::write(&temp, &first_text).unwrap();

        let loaded = parse_glc(temp.to_string_lossy().into_owned())
            .unwrap_or_else(|e| panic!("falha relendo {}: {e}", temp.display()));

        let loaded_text = loaded.to_string();
        let second = simplify(loaded);

        fs::remove_file(&temp).ok();

        assert_eq!(
            first_text,
            loaded_text,
            "roundtrip de texto falhou para {}",
            path.display()
        );

        assert_eq!(
            first,
            second,
            "simplificação não foi idempotente para {}",
            path.display()
        );
    }
}
