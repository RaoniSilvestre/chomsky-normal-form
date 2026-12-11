use std::{cell::UnsafeCell, fs::File};

struct Log(UnsafeCell<Option<File>>);

// SAFETY: o programa é single-threaded; o logger nunca é acessado concorrentemente.
unsafe impl Sync for Log {}

static LOG: Log = Log(UnsafeCell::new(None));

pub fn init(verbose: bool) -> std::io::Result<()> {
    // SAFETY: chamada única no main, antes de qualquer log.
    let log = unsafe { &mut *LOG.0.get() };

    *log = if verbose {
        Some(File::create("chomsky.log")?)
    } else {
        None
    };

    Ok(())
}

/// # Safety
/// O chamador garante que não existe outro `&mut File` ativo para o logger.
pub unsafe fn get_log() -> Option<&'static mut File> {
    // SAFETY: garantido pelo contrato da função.
    unsafe { (*LOG.0.get()).as_mut() }
}

macro_rules! log {
    ($title:expr, $glc:expr) => {{
        // SAFETY: uso sequencial, sem concorrência.
        if let Some(log) = unsafe { $crate::logger::get_log() } {
            use std::io::Write;

            let _ = writeln!(log, "===== {} =====", $title);
            let _ = writeln!(log, "{}", $glc);
            let _ = writeln!(log);
        }
    }};
}

pub(crate) use log;
