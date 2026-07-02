// simpleini_ffi.h — C ABI shim for SimpleIni (CSimpleIniA)
#pragma once
#include <stddef.h>
#include <stdio.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef enum simpleini_status_t {
    SIMPLEINI_OK       =  0,
    SIMPLEINI_UPDATED  =  1,
    SIMPLEINI_INSERTED =  2,
    SIMPLEINI_FAIL     = -1,
    SIMPLEINI_NOMEM    = -2,
    SIMPLEINI_FILE     = -3,
} simpleini_status_t;

typedef struct simpleini_t simpleini_t;

// Wraps CSimpleIniTempl<char, SI_NoCase<char>, SI_ConvertA<char>>.
simpleini_status_t simpleini_create(simpleini_t** out,
                                     int is_utf8, int multi_key, int multi_line);
void               simpleini_destroy(simpleini_t* handle);
void               simpleini_reset(simpleini_t* handle);
int                simpleini_is_empty(const simpleini_t* handle);

simpleini_status_t simpleini_load_file(simpleini_t* handle, const char* path);
simpleini_status_t simpleini_load_data(simpleini_t* handle, const char* data, size_t len);

simpleini_status_t simpleini_save_file(simpleini_t* handle, const char* path, int add_signature);
simpleini_status_t simpleini_save_string(simpleini_t* handle, char** out_data, size_t* out_len, int add_signature);
void               simpleini_free_string(char* data);

// Returns a pointer owned by the SimpleIni object. Do not free.
const char* simpleini_get_value(const simpleini_t* handle,
                                 const char* section, const char* key,
                                 const char* default_value, int* out_has_multiple);
long  simpleini_get_long_value(const simpleini_t* handle,
                                const char* section, const char* key,
                                long default_value, int* out_has_multiple);
int   simpleini_get_bool_value(const simpleini_t* handle,
                                const char* section, const char* key,
                                int default_value, int* out_has_multiple);
double simpleini_get_double_value(const simpleini_t* handle,
                                   const char* section, const char* key,
                                   double default_value, int* out_has_multiple);

simpleini_status_t simpleini_set_value(simpleini_t* handle,
                                        const char* section, const char* key,
                                        const char* value, const char* comment);
simpleini_status_t simpleini_set_long_value(simpleini_t* handle,
                                             const char* section, const char* key,
                                             long value, const char* comment,
                                             int use_hex, int force_replace);
simpleini_status_t simpleini_set_bool_value(simpleini_t* handle,
                                             const char* section, const char* key,
                                             int value, const char* comment,
                                             int force_replace);
simpleini_status_t simpleini_set_double_value(simpleini_t* handle,
                                               const char* section, const char* key,
                                               double value, const char* comment,
                                               int force_replace);

typedef void (*simpleini_name_cb_t)(const char* name, void* user_data);
typedef void (*simpleini_kv_cb_t)(const char* key, const char* value, void* user_data);
void simpleini_get_all_sections(const simpleini_t* handle, simpleini_name_cb_t cb, void* user_data);
void simpleini_get_all_keys(const simpleini_t* handle, const char* section,
                             simpleini_name_cb_t cb, void* user_data);
void simpleini_get_all_values(const simpleini_t* handle, const char* section, const char* key,
                               simpleini_name_cb_t cb, void* user_data);
void simpleini_get_section(const simpleini_t* handle, const char* section,
                            simpleini_kv_cb_t cb, void* user_data);
int  simpleini_get_section_size(const simpleini_t* handle, const char* section);

// Returns true (1) if the section or key was found and deleted.
int  simpleini_delete(simpleini_t* handle, const char* section, const char* key, int remove_empty);
int  simpleini_delete_value(simpleini_t* handle, const char* section, const char* key,
                             const char* value, int remove_empty);
int  simpleini_section_exists(const simpleini_t* handle, const char* section);
int  simpleini_key_exists(const simpleini_t* handle, const char* section, const char* key);

const char* simpleini_last_error_message(void);

// Configuration setters / getters
simpleini_status_t simpleini_set_unicode(simpleini_t* handle, int is_utf8);
int               simpleini_is_unicode(const simpleini_t* handle);
simpleini_status_t simpleini_set_multi_key(simpleini_t* handle, int allow);
int               simpleini_is_multi_key(const simpleini_t* handle);
simpleini_status_t simpleini_set_multi_line(simpleini_t* handle, int allow);
int               simpleini_is_multi_line(const simpleini_t* handle);
simpleini_status_t simpleini_set_spaces(simpleini_t* handle, int spaces);
int               simpleini_using_spaces(const simpleini_t* handle);
simpleini_status_t simpleini_set_quotes(simpleini_t* handle, int quotes);
int               simpleini_using_quotes(const simpleini_t* handle);
simpleini_status_t simpleini_set_allow_key_only(simpleini_t* handle, int allow);
int               simpleini_get_allow_key_only(const simpleini_t* handle);

// CSimpleIniCaseA (case-sensitive variant) — separate opaque type.
typedef struct simpleini_case_t simpleini_case_t;

simpleini_status_t simpleini_case_create(simpleini_case_t** out, int is_utf8, int multi_key, int multi_line);
void               simpleini_case_destroy(simpleini_case_t* handle);
simpleini_status_t simpleini_case_load_data(simpleini_case_t* handle, const char* data, size_t len);
const char*        simpleini_case_get_value(const simpleini_case_t* handle, const char* section, const char* key, const char* default_value, int* out_has_multiple);
int                simpleini_case_section_exists(const simpleini_case_t* handle, const char* section);
int                simpleini_case_key_exists(const simpleini_case_t* handle, const char* section, const char* key);
simpleini_status_t simpleini_case_set_value(simpleini_case_t* handle, const char* section, const char* key, const char* value, const char* comment);
int                simpleini_case_delete(simpleini_case_t* handle, const char* section, const char* key, int remove_empty);
void               simpleini_case_get_all_keys(const simpleini_case_t* handle, const char* section, simpleini_name_cb_t cb, void* user_data);
int                simpleini_case_get_section_size(const simpleini_case_t* handle, const char* section);
void               simpleini_case_get_all_sections(const simpleini_case_t* handle, simpleini_name_cb_t cb, void* user_data);

// Converter: GetConverter + ConvertToStore.
// Copies the converted result into a newly-allocated, NUL-terminated buffer owned by caller.
// Must be freed with simpleini_free_string.
simpleini_status_t simpleini_convert_to_store(const simpleini_t* handle, const char* input, char** output, size_t* output_len);

// UTF-8 BOM signature constant: mirrors SI_UTF8_SIGNATURE "\xEF\xBB\xBF".
const char* simpleini_utf8_signature(void);

// ---- ffi-4: FILE*, istream/ostream, OutputWriter callback ----

// Load from a FILE pointer. The caller owns the FILE* and must fclose it.
// Mirrors CSimpleIniA::LoadFile(FILE*).
simpleini_status_t simpleini_load_file_fp(simpleini_t* handle, FILE* fp);

// Save to a FILE pointer. The caller owns the FILE* and must fclose it.
// Mirrors CSimpleIniA::SaveFile(FILE*, bool).
simpleini_status_t simpleini_save_file_fp(const simpleini_t* handle, FILE* fp, int add_signature);

// OutputWriter callback. The shim creates a CSimpleIniA::OutputWriter subclass
// that forwards Write(const char*) to this callback.
typedef void (*simpleini_write_cb_t)(const char* data, void* user_data);

// Save via OutputWriter using a C callback. The callback receives each chunk
// as a NUL-terminated string. Mirrors CSimpleIniA::Save(OutputWriter&, bool).
simpleini_status_t simpleini_save_output_writer(const simpleini_t* handle,
                                                 simpleini_write_cb_t cb,
                                                 void* user_data,
                                                 int add_signature);

#ifdef SI_SUPPORT_IOSTREAMS
// Load INI data from a std::istream (passed as void* to avoid C++ type in header).
// Use simpleini_load_data_istream_file() instead when loading from a file path.
// Mirrors CSimpleIniA::LoadData(std::istream&).
simpleini_status_t simpleini_load_data_istream(simpleini_t* handle, void* istream_ptr);

// Convenience: open ifstream from path and call LoadData(istream&).
// Mirrors CSimpleIniA::LoadData(std::istream&) via std::ifstream.
simpleini_status_t simpleini_load_data_istream_file(simpleini_t* handle, const char* path);

// Save INI data to a std::ostream (passed as void* to avoid C++ type in header).
// Mirrors CSimpleIniA::Save(std::ostream&, bool).
simpleini_status_t simpleini_save_ostream(const simpleini_t* handle, void* ostream_ptr, int add_signature);

// Convenience: open ofstream from path, call Save(ostream), close.
// Mirrors CSimpleIniA::Save(std::ostream&, bool) via std::ofstream.
simpleini_status_t simpleini_save_ostream_file(const simpleini_t* handle, const char* path, int add_signature);

// Load data through std::istream, then immediately load again.
// Exercises the NUL-detection path and bCopyStrings=true for istream loads.
simpleini_status_t simpleini_load_istream_twice(simpleini_t* handle,
                                                 const char* data1, size_t len1,
                                                 const char* data2, size_t len2);
#endif // SI_SUPPORT_IOSTREAMS

// ---- Coverage-targeted shim functions -----------------------------------

// Load data, then immediately load again — exercises the bCopyStrings=true
// code path (state save / undo mechanism) in LoadData.
simpleini_status_t simpleini_load_data_twice(simpleini_t* handle,
                                              const char* data1, size_t len1,
                                              const char* data2, size_t len2);

// Load a raw data buffer directly via LoadFile(FILE*) path.
// Uses fmemopen (POSIX) or tmpfile to create an in-memory FILE*.
simpleini_status_t simpleini_load_file_mem(simpleini_t* handle,
                                            const char* data, size_t len);

// ---- Coverage hooks (controlled failure injection) -----------------------

// Set the number of successful AddEntry calls before the next one is forced
// to fail with SI_FAIL. When n>=0, the nth AddEntry inside LoadData will fail,
// triggering the incremental undo/rollback path. Set to -1 to disable.
// Must call before LoadData/LoadFile/LoadData(istream) for effect to take
// place in the next parse.
void simpleini_coverage_set_add_entry_fail_after(int n);
int  simpleini_coverage_get_add_entry_fail_after(void);

void simpleini_coverage_set_converter_fail_after(int n);

#ifdef SI_CONVERT_GENERIC
// ---- CSimpleIniW shim (wide-char, case-insensitive) ------------------------

typedef struct simpleini_w_t simpleini_w_t;

simpleini_status_t simpleini_w_create(simpleini_w_t** out,
                                       int is_utf8, int multi_key, int multi_line);
void               simpleini_w_destroy(simpleini_w_t* handle);
simpleini_status_t simpleini_w_load_file(simpleini_w_t* handle, const char* path);
simpleini_status_t simpleini_w_load_data(simpleini_w_t* handle, const char* data, size_t len);

// Returns a UTF-8 pointer owned by the SimpleIniW object. Do not free.
const char* simpleini_w_get_value(const simpleini_w_t* handle,
                                   const char* section, const char* key,
                                   const char* default_value, int* out_has_multiple);

simpleini_status_t simpleini_w_save_string(const simpleini_w_t* handle,
                                           char** out_data, size_t* out_len,
                                           int add_signature);

// ---- SI_UTF8 low-level encoding/decoding ----------------------------------

// Mirrors SI_UTF8::Decode: reads one code point from UTF-8 source.
// Advances *src on success. Returns 1 on success, 0 on failure.
int simpleini_utf8_decode(const char** src, const char* end, unsigned int* cp);

// Mirrors SI_UTF8::Encode: writes one code point as UTF-8.
// Returns number of bytes written (1-4) or -1 on error.
int simpleini_utf8_encode(unsigned int cp, char* dst, int cap);

// Returns the SI_UTF8::REPLACEMENT character (U+FFFD).
unsigned int simpleini_utf8_replacement(void);
#endif // SI_CONVERT_GENERIC

#ifdef __cplusplus
}
#endif
