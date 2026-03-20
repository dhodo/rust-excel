#ifndef JSON_TO_XLSX_H
#define JSON_TO_XLSX_H

#ifdef __cplusplus
extern "C" {
#endif

char* generate_xlsx_from_json(const char* json_input, const char* output_path);
char* generate_xlsx_from_json_file(const char* json_path, const char* output_path);
void free_rust_string(char* ptr);

#ifdef __cplusplus
}
#endif

#endif