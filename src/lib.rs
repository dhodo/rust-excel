use rust_xlsxwriter::{DocProperties, Workbook, Worksheet, XlsxError, Format, FormatAlign, Color};
use serde::Deserialize;
use serde_json::Value;
use std::ffi::{CStr, CString};
use std::fs;
use std::os::raw::c_char;
use std::path::Path;

#[derive(Debug, Deserialize)]
pub struct InputData {
    #[serde(default)]
    pub workbook_name: Option<String>,
    pub sheets: Vec<SheetData>,
}

#[derive(Debug, Deserialize)]
pub struct SheetData {
    pub name: String,
    pub rows: Vec<Vec<Value>>,
}

fn write_cell(
    worksheet: &mut Worksheet,
    row: u32,
    col: u16,
    value: &Value,
    format: Option<&Format>,
) -> Result<(), XlsxError> {
    match value {
        Value::Null => {
            // No escribimos nada: la celda queda vacía.
        }
        Value::Bool(v) => {
            worksheet.write_boolean_with_format(row, col, *v, format.unwrap())?;
        }
        Value::Number(n) => {
            worksheet.write_number_with_format(row, col, n.as_f64().unwrap_or(0.0), format.unwrap())?;
        }
        Value::String(s) => {
            worksheet.write_string_with_format(row, col, s, format.unwrap())?;
        }
        Value::Array(_) | Value::Object(_) => {
            // Si te pasan arrays/objetos los serializamos como JSON texto.
            worksheet.write_string(row, col, value.to_string())?;
        }
    }

    Ok(())
}

pub fn generate_xlsx_from_str(json_input: &str, output_path: &str) -> Result<(), String> {
    let parsed: InputData =
        serde_json::from_str(json_input).map_err(|e| format!("JSON inválido: {e}"))?;

    generate_xlsx_from_data(&parsed, output_path)
}

pub fn generate_xlsx_from_file<P: AsRef<Path>, Q: AsRef<Path>>(
    json_path: P,
    output_path: Q,
) -> Result<(), String> {
    let json_content = fs::read_to_string(&json_path)
        .map_err(|e| format!("No se pudo leer el JSON '{}': {e}", json_path.as_ref().display()))?;

    generate_xlsx_from_str(
        &json_content,
        &output_path.as_ref().to_string_lossy(),
    )
}

pub fn generate_xlsx_from_data(data: &InputData, output_path: &str) -> Result<(), String> {
    if data.sheets.is_empty() {
        return Err("El JSON debe contener al menos una hoja en 'sheets'".to_string());
    }

    let base_format = Format::new()
    .set_font_color(Color::Purple)
    .set_background_color(Color::Green);

    let header_format = Format::new()
        .set_bold()
        .set_align(FormatAlign::Center)
        .set_font_color(Color::White)
        .set_background_color(Color::Orange);

    let mut workbook = Workbook::new();

    if let Some(name) = &data.workbook_name {
        if !name.trim().is_empty() {
            workbook.set_properties(&DocProperties::new().set_title(name));
        }
    }

    for sheet in &data.sheets {
        let worksheet = workbook.add_worksheet();

        worksheet
            .set_name(&sheet.name)
            .map_err(|e| format!("Nombre de hoja inválido '{}': {e}", sheet.name))?;

        for (r, row_data) in sheet.rows.iter().enumerate() {
            let row = u32::try_from(r).map_err(|_| "Demasiadas filas para Excel".to_string())?;

            for (c, cell_value) in row_data.iter().enumerate() {
                let col = u16::try_from(c)
                    .map_err(|_| "Demasiadas columnas para Excel".to_string())?;

                let format = if r == 0 {
                    Some(&header_format)
                } else {
                    Some(&base_format)
                };

                write_cell(worksheet, row, col, cell_value, format)
                    .map_err(|e| format!("Error escribiendo celda [{r},{c}]: {e}"))?;
            }
        }

        worksheet.autofit();
    }

    workbook
        .save(output_path)
        .map_err(|e| format!("No se pudo guardar el XLSX '{}': {e}", output_path))?;

    Ok(())
}

fn json_ptr_to_str<'a>(ptr: *const c_char) -> Result<&'a str, String> {
    if ptr.is_null() {
        return Err("Puntero nulo recibido".to_string());
    }

    let c_str = unsafe { CStr::from_ptr(ptr) };

    c_str
        .to_str()
        .map_err(|_| "La cadena recibida no es UTF-8 válido".to_string())
}

fn to_c_string_ptr(s: String) -> *mut c_char {
    CString::new(s)
        .unwrap_or_else(|_| CString::new("Error interno").unwrap())
        .into_raw()
}

/// API C para usar desde otros lenguajes.
/// Devuelve NULL si fue bien.
/// Devuelve char* con error si falló.
#[no_mangle]
pub extern "C" fn generate_xlsx_from_json(
    json_input: *const c_char,
    output_path: *const c_char,
) -> *mut c_char {
    let result = (|| -> Result<(), String> {
        let json_str = json_ptr_to_str(json_input)?;
        let path_str = json_ptr_to_str(output_path)?;

        if path_str.trim().is_empty() {
            return Err("La ruta de salida no puede estar vacía".to_string());
        }

        generate_xlsx_from_str(json_str, path_str)
    })();

    match result {
        Ok(_) => std::ptr::null_mut(),
        Err(err) => to_c_string_ptr(err),
    }
}

/// Variante útil si desde Symfony/C prefieres pasar una ruta a un JSON ya guardado.
#[no_mangle]
pub extern "C" fn generate_xlsx_from_json_file(
    json_path: *const c_char,
    output_path: *const c_char,
) -> *mut c_char {
    let result = (|| -> Result<(), String> {
        let json_path_str = json_ptr_to_str(json_path)?;
        let output_path_str = json_ptr_to_str(output_path)?;

        if json_path_str.trim().is_empty() {
            return Err("La ruta del JSON no puede estar vacía".to_string());
        }

        if output_path_str.trim().is_empty() {
            return Err("La ruta de salida no puede estar vacía".to_string());
        }

        generate_xlsx_from_file(json_path_str, output_path_str)
    })();

    match result {
        Ok(_) => std::ptr::null_mut(),
        Err(err) => to_c_string_ptr(err),
    }
}

#[no_mangle]
pub extern "C" fn free_rust_string(ptr: *mut c_char) {
    if ptr.is_null() {
        return;
    }

    unsafe {
        let _ = CString::from_raw(ptr);
    }
}