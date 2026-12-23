use std::collections::HashMap;
use std::path::Path;

use tauri::{AppHandle, State};

use crate::compile::latex;
use crate::compile::{compiler, pdf_standards::PdfVariant};
use crate::db::Store;
use crate::drive::drawing_inputs::add_values;
use crate::drive::workspace::target_compile_input;

fn is_plain_name(name: &str) -> bool {
    !name.trim().is_empty() && !name.starts_with('.') && !name.contains(['/', '\\', ':', '\0'])
}

#[tauri::command(async)]
pub fn export_batch_row(
    app: AppHandle,
    store: State<'_, Store>,
    path: String,
    entrypoint: Option<String>,
    values: HashMap<String, String>,
    folder: String,
    file_name: String,
) -> Result<(), String> {
    if !is_plain_name(&file_name) {
        return Err(format!("'{file_name}' cannot be used as a file name"));
    }
    let (entrypoint, mut files) = target_compile_input(&app, &store, &path, entrypoint, None)?;
    if latex::is_latex_file(&entrypoint) {
        return Err("Batch export needs a Typst file".to_string());
    }
    add_values(&mut files, values);
    let pdf = compiler::export_pdf(entrypoint, files, PdfVariant::Plain)
        .map_err(|diagnostics| diagnostics.into_iter().map(|diagnostic| diagnostic.message).collect::<Vec<_>>().join("; "))?;
    std::fs::write(Path::new(&folder).join(format!("{file_name}.pdf")), pdf).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::is_plain_name;

    #[test]
    fn names_stay_in_the_chosen_folder() {
        assert!(is_plain_name("Letter to Ada"));
        assert!(!is_plain_name("../Ada"));
        assert!(!is_plain_name(".."));
        assert!(!is_plain_name(" "));
    }
}
