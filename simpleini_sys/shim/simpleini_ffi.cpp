// simpleini_ffi.cpp — C ABI shim implementation for SimpleIni
#include "simpleini_ffi.h"
#include "SimpleIni.h"
#include <exception>
#include <cstring>
#include <string>
#ifdef SI_SUPPORT_IOSTREAMS
#include <iostream>
#include <fstream>
#include <sstream>
#endif
#include <cstdio>

// Concrete instantiation: case-insensitive, char-based, with MBCS/UTF-8 conversion
typedef CSimpleIniTempl<char, SI_NoCase<char>, SI_ConvertA<char>> CSimpleIniA;

// Concrete instantiation: case-sensitive, char-based, with MBCS/UTF-8 conversion
typedef CSimpleIniTempl<char, SI_Case<char>, SI_ConvertA<char>> CSimpleIniCaseA;

#ifdef SI_CONVERT_GENERIC
// Concrete instantiation: case-insensitive, wide-char, with UTF-8/wchar_t conversion
typedef CSimpleIniTempl<wchar_t, SI_NoCase<wchar_t>, SI_ConvertW<wchar_t>> CSimpleIniW;

// Opaque handle for CSimpleIniW.
struct simpleini_w_t {
    CSimpleIniW ini;
    mutable std::string cached_value;
    mutable std::wstring wsection;
    mutable std::wstring wkey;
};
#endif

// ── Coverage hook globals (single definition for extern declarations) ──
#ifdef SIMPLEINI_COVERAGE
namespace simpleini_coverage {
    int g_add_entry_fail_after = -1;
    int g_converter_fail_after = -1;
}
#endif

// Opaque handle: matches the forward-declared `typedef struct simpleini_t simpleini_t;` in the header.
struct simpleini_t {
    CSimpleIniA ini;
};

// Opaque handle for CSimpleIniCaseA.
struct simpleini_case_t {
    CSimpleIniCaseA ini;
};

namespace {
thread_local std::string g_last_error;

simpleini_status_t fail(const char* msg) noexcept {
    g_last_error = msg ? msg : "";
    return SIMPLEINI_FAIL;
}

simpleini_status_t translate() noexcept {
    try { throw; }
    catch (const std::exception& ex) { return fail(ex.what()); }
    catch (...) { return fail("unknown C++ exception"); }
}

simpleini_status_t to_status(SI_Error e) noexcept {
    if (e >= 0) return static_cast<simpleini_status_t>(e);
    return fail("SI_Error < 0");
}
} // anonymous namespace

extern "C" simpleini_status_t simpleini_create(simpleini_t** out,
                                                int is_utf8, int multi_key, int multi_line) {
    if (!out) return SIMPLEINI_FAIL;
    *out = nullptr;
    try {
        auto* obj = new simpleini_t();
        obj->ini.SetUnicode(is_utf8 != 0);
        obj->ini.SetMultiKey(multi_key != 0);
        obj->ini.SetMultiLine(multi_line != 0);
        *out = obj;
        return SIMPLEINI_OK;
    } catch (...) { return translate(); }
}

extern "C" void simpleini_destroy(simpleini_t* handle) { delete handle; }
extern "C" void simpleini_reset(simpleini_t* handle) {
    if (handle) handle->ini.Reset();
}
extern "C" int simpleini_is_empty(const simpleini_t* handle) {
    if (!handle) return 1;
    return handle->ini.IsEmpty() ? 1 : 0;
}

extern "C" simpleini_status_t simpleini_load_file(simpleini_t* handle, const char* path) {
    if (!handle || !path) return SIMPLEINI_FAIL;
    try { return to_status(handle->ini.LoadFile(path)); }
    catch (...) { return translate(); }
}

extern "C" simpleini_status_t simpleini_load_data(simpleini_t* handle, const char* data, size_t len) {
    if (!handle || !data) return SIMPLEINI_FAIL;
    try { return to_status(handle->ini.LoadData(data, len)); }
    catch (...) { return translate(); }
}

extern "C" simpleini_status_t simpleini_save_file(simpleini_t* handle, const char* path, int add_signature) {
    if (!handle || !path) return SIMPLEINI_FAIL;
    try { return to_status(handle->ini.SaveFile(path, add_signature != 0)); }
    catch (...) { return translate(); }
}

extern "C" simpleini_status_t simpleini_save_string(simpleini_t* handle, char** out_data, size_t* out_len, int add_signature) {
    if (!handle || !out_data || !out_len) return SIMPLEINI_FAIL;
    *out_data = nullptr;
    *out_len = 0;
    try {
        std::string buf;
        SI_Error rc = handle->ini.Save(buf, add_signature != 0);
        if (rc < 0) return to_status(rc);
        auto* copy = new char[buf.size() + 1];
        std::memcpy(copy, buf.data(), buf.size());
        copy[buf.size()] = '\0';
        *out_data = copy;
        *out_len = buf.size();
        return static_cast<simpleini_status_t>(rc);
    } catch (...) { return translate(); }
}

extern "C" void simpleini_free_string(char* data) { delete[] data; }

extern "C" const char* simpleini_get_value(const simpleini_t* handle,
                                            const char* section, const char* key,
                                            const char* default_value, int* out_has_multiple) {
    if (!handle) return default_value;
    bool tmp = false;
    const char* val = handle->ini.GetValue(section, key, default_value, &tmp);
    if (out_has_multiple) *out_has_multiple = tmp ? 1 : 0;
    return val;
}

extern "C" long simpleini_get_long_value(const simpleini_t* handle,
                                          const char* section, const char* key,
                                          long default_value, int* out_has_multiple) {
    if (!handle) return default_value;
    bool tmp = false;
    long val = handle->ini.GetLongValue(section, key, default_value, &tmp);
    if (out_has_multiple) *out_has_multiple = tmp ? 1 : 0;
    return val;
}

extern "C" int simpleini_get_bool_value(const simpleini_t* handle,
                                         const char* section, const char* key,
                                         int default_value, int* out_has_multiple) {
    if (!handle) return default_value;
    bool tmp = false;
    bool val = handle->ini.GetBoolValue(section, key, default_value != 0, &tmp);
    if (out_has_multiple) *out_has_multiple = tmp ? 1 : 0;
    return val ? 1 : 0;
}

extern "C" simpleini_status_t simpleini_set_value(simpleini_t* handle,
                                                   const char* section, const char* key,
                                                   const char* value, const char* comment) {
    if (!handle) return SIMPLEINI_FAIL;
    try { return to_status(handle->ini.SetValue(section, key, value, comment, false)); }
    catch (...) { return translate(); }
}

extern "C" simpleini_status_t simpleini_set_long_value(simpleini_t* handle,
                                                        const char* section, const char* key,
                                                        long value, const char* comment,
                                                        int use_hex, int force_replace) {
    if (!handle) return SIMPLEINI_FAIL;
    try { return to_status(handle->ini.SetLongValue(section, key, value, comment, use_hex != 0, force_replace != 0)); }
    catch (...) { return translate(); }
}

extern "C" simpleini_status_t simpleini_set_bool_value(simpleini_t* handle,
                                                        const char* section, const char* key,
                                                        int value, const char* comment,
                                                        int force_replace) {
    if (!handle) return SIMPLEINI_FAIL;
    try { return to_status(handle->ini.SetBoolValue(section, key, value != 0, comment, force_replace != 0)); }
    catch (...) { return translate(); }
}

extern "C" void simpleini_get_all_sections(const simpleini_t* handle, simpleini_name_cb_t cb, void* user_data) {
    if (!handle || !cb) return;
    try {
        CSimpleIniA::TNamesDepend names;
        handle->ini.GetAllSections(names);
        for (const auto& entry : names) {
            cb(entry.pItem, user_data);
        }
    } catch (...) { /* swallow */ }
}

extern "C" void simpleini_get_all_keys(const simpleini_t* handle, const char* section,
                                        simpleini_name_cb_t cb, void* user_data) {
    if (!handle || !section || !cb) return;
    try {
        CSimpleIniA::TNamesDepend names;
        if (!handle->ini.GetAllKeys(section, names)) return;
        for (const auto& entry : names) {
            cb(entry.pItem, user_data);
        }
    } catch (...) { /* swallow */ }
}

extern "C" int simpleini_get_section_size(const simpleini_t* handle, const char* section) {
    if (!handle || !section) return -1;
    try { return handle->ini.GetSectionSize(section); }
    catch (...) { return -1; }
}

extern "C" int simpleini_delete(simpleini_t* handle, const char* section, const char* key, int remove_empty) {
    if (!handle || !section) return 0;
    try { return handle->ini.Delete(section, key, remove_empty != 0) ? 1 : 0; }
    catch (...) { return 0; }
}

extern "C" int simpleini_section_exists(const simpleini_t* handle, const char* section) {
    if (!handle || !section) return 0;
    try { return handle->ini.SectionExists(section) ? 1 : 0; }
    catch (...) { return 0; }
}

extern "C" int simpleini_key_exists(const simpleini_t* handle, const char* section, const char* key) {
    if (!handle || !section || !key) return 0;
    try { return handle->ini.KeyExists(section, key) ? 1 : 0; }
    catch (...) { return 0; }
}

extern "C" const char* simpleini_last_error_message(void) {
    return g_last_error.c_str();
}

// ---- Configuration setters / getters ----

extern "C" simpleini_status_t simpleini_set_unicode(simpleini_t* handle, int is_utf8) {
    if (!handle) return SIMPLEINI_FAIL;
    try {
        handle->ini.SetUnicode(is_utf8 != 0);
        return SIMPLEINI_OK;
    } catch (...) { return translate(); }
}

extern "C" int simpleini_is_unicode(const simpleini_t* handle) {
    if (!handle) return 0;
    return handle->ini.IsUnicode() ? 1 : 0;
}

extern "C" simpleini_status_t simpleini_set_multi_key(simpleini_t* handle, int allow) {
    if (!handle) return SIMPLEINI_FAIL;
    try {
        handle->ini.SetMultiKey(allow != 0);
        return SIMPLEINI_OK;
    } catch (...) { return translate(); }
}

extern "C" int simpleini_is_multi_key(const simpleini_t* handle) {
    if (!handle) return 0;
    return handle->ini.IsMultiKey() ? 1 : 0;
}

extern "C" simpleini_status_t simpleini_set_multi_line(simpleini_t* handle, int allow) {
    if (!handle) return SIMPLEINI_FAIL;
    try {
        handle->ini.SetMultiLine(allow != 0);
        return SIMPLEINI_OK;
    } catch (...) { return translate(); }
}

extern "C" int simpleini_is_multi_line(const simpleini_t* handle) {
    if (!handle) return 0;
    return handle->ini.IsMultiLine() ? 1 : 0;
}

extern "C" simpleini_status_t simpleini_set_spaces(simpleini_t* handle, int spaces) {
    if (!handle) return SIMPLEINI_FAIL;
    try {
        handle->ini.SetSpaces(spaces != 0);
        return SIMPLEINI_OK;
    } catch (...) { return translate(); }
}

extern "C" int simpleini_using_spaces(const simpleini_t* handle) {
    if (!handle) return 0;
    return handle->ini.UsingSpaces() ? 1 : 0;
}

extern "C" simpleini_status_t simpleini_set_quotes(simpleini_t* handle, int quotes) {
    if (!handle) return SIMPLEINI_FAIL;
    try {
        handle->ini.SetQuotes(quotes != 0);
        return SIMPLEINI_OK;
    } catch (...) { return translate(); }
}

extern "C" int simpleini_using_quotes(const simpleini_t* handle) {
    if (!handle) return 0;
    return handle->ini.UsingQuotes() ? 1 : 0;
}

extern "C" simpleini_status_t simpleini_set_allow_key_only(simpleini_t* handle, int allow) {
    if (!handle) return SIMPLEINI_FAIL;
    try {
        handle->ini.SetAllowKeyOnly(allow != 0);
        return SIMPLEINI_OK;
    } catch (...) { return translate(); }
}

extern "C" int simpleini_get_allow_key_only(const simpleini_t* handle) {
    if (!handle) return 0;
    return handle->ini.GetAllowKeyOnly() ? 1 : 0;
}

// ---- Numeric extensions (ffi-2) ----

extern "C" double simpleini_get_double_value(const simpleini_t* handle,
                                              const char* section, const char* key,
                                              double default_value, int* out_has_multiple) {
    if (!handle) return default_value;
    bool tmp = false;
    double val = handle->ini.GetDoubleValue(section, key, default_value, &tmp);
    if (out_has_multiple) *out_has_multiple = tmp ? 1 : 0;
    return val;
}

extern "C" simpleini_status_t simpleini_set_double_value(simpleini_t* handle,
                                                          const char* section, const char* key,
                                                          double value, const char* comment,
                                                          int force_replace) {
    if (!handle) return SIMPLEINI_FAIL;
    try { return to_status(handle->ini.SetDoubleValue(section, key, value, comment, force_replace != 0)); }
    catch (...) { return translate(); }
}

// ---- GetAllValues (callback-based) ----

extern "C" void simpleini_get_all_values(const simpleini_t* handle, const char* section, const char* key,
                                          simpleini_name_cb_t cb, void* user_data) {
    if (!handle || !section || !key || !cb) return;
    try {
        CSimpleIniA::TNamesDepend values;
        if (!handle->ini.GetAllValues(section, key, values)) return;
        for (const auto& entry : values) {
            cb(entry.pItem, user_data);
        }
    } catch (...) { /* swallow */ }
}

// ---- GetSection (callback-based, delivers key/value pairs) ----

extern "C" void simpleini_get_section(const simpleini_t* handle, const char* section,
                                       simpleini_kv_cb_t cb, void* user_data) {
    if (!handle || !section || !cb) return;
    try {
        CSimpleIniA::TNamesDepend names;
        if (!handle->ini.GetAllKeys(section, names)) return;
        for (const auto& entry : names) {
            const char* val = handle->ini.GetValue(section, entry.pItem, nullptr, nullptr);
            cb(entry.pItem, val ? val : "", user_data);
        }
    } catch (...) { /* swallow */ }
}

// ---- DeleteValue ----

extern "C" int simpleini_delete_value(simpleini_t* handle, const char* section, const char* key,
                                       const char* value, int remove_empty) {
    if (!handle || !section || !key) return 0;
    try { return handle->ini.DeleteValue(section, key, value, remove_empty != 0) ? 1 : 0; }
    catch (...) { return 0; }
}

// ---- CSimpleIniCaseA (case-sensitive) ----

extern "C" simpleini_status_t simpleini_case_create(simpleini_case_t** out,
                                                     int is_utf8, int multi_key, int multi_line) {
    if (!out) return SIMPLEINI_FAIL;
    *out = nullptr;
    try {
        auto* obj = new simpleini_case_t();
        obj->ini.SetUnicode(is_utf8 != 0);
        obj->ini.SetMultiKey(multi_key != 0);
        obj->ini.SetMultiLine(multi_line != 0);
        *out = obj;
        return SIMPLEINI_OK;
    } catch (...) { return translate(); }
}

extern "C" void simpleini_case_destroy(simpleini_case_t* handle) { delete handle; }

extern "C" simpleini_status_t simpleini_case_load_data(simpleini_case_t* handle,
                                                        const char* data, size_t len) {
    if (!handle || !data) return SIMPLEINI_FAIL;
    try { return to_status(handle->ini.LoadData(data, len)); }
    catch (...) { return translate(); }
}

extern "C" const char* simpleini_case_get_value(const simpleini_case_t* handle,
                                                  const char* section, const char* key,
                                                  const char* default_value, int* out_has_multiple) {
    if (!handle) return default_value;
    bool tmp = false;
    const char* val = handle->ini.GetValue(section, key, default_value, &tmp);
    if (out_has_multiple) *out_has_multiple = tmp ? 1 : 0;
    return val;
}

extern "C" int simpleini_case_section_exists(const simpleini_case_t* handle, const char* section) {
    if (!handle || !section) return 0;
    try { return handle->ini.SectionExists(section) ? 1 : 0; }
    catch (...) { return 0; }
}

extern "C" int simpleini_case_key_exists(const simpleini_case_t* handle, const char* section, const char* key) {
    if (!handle || !section || !key) return 0;
    try { return handle->ini.KeyExists(section, key) ? 1 : 0; }
    catch (...) { return 0; }
}

extern "C" simpleini_status_t simpleini_case_set_value(simpleini_case_t* handle,
                                                        const char* section, const char* key,
                                                        const char* value, const char* comment) {
    if (!handle) return SIMPLEINI_FAIL;
    try { return to_status(handle->ini.SetValue(section, key, value, comment)); }
    catch (...) { return translate(); }
}

extern "C" int simpleini_case_delete(simpleini_case_t* handle,
                                      const char* section, const char* key, int remove_empty) {
    if (!handle || !section) return 0;
    try { return handle->ini.Delete(section, key, remove_empty != 0) ? 1 : 0; }
    catch (...) { return 0; }
}

extern "C" void simpleini_case_get_all_keys(const simpleini_case_t* handle, const char* section,
                                             simpleini_name_cb_t cb, void* user_data) {
    if (!handle || !section || !cb) return;
    try {
        CSimpleIniCaseA::TNamesDepend keys;
        if (!handle->ini.GetAllKeys(section, keys)) return;
        for (const auto& k : keys) cb(k.pItem, user_data);
    } catch (...) {}
}

extern "C" int simpleini_case_get_section_size(const simpleini_case_t* handle, const char* section) {
    if (!handle || !section) return -1;
    try { return handle->ini.GetSectionSize(section); }
    catch (...) { return -1; }
}

extern "C" void simpleini_case_get_all_sections(const simpleini_case_t* handle, simpleini_name_cb_t cb, void* user_data) {
    if (!handle || !cb) return;
    try {
        CSimpleIniCaseA::TNamesDepend sections;
        handle->ini.GetAllSections(sections);
        for (const auto& s : sections) cb(s.pItem, user_data);
    } catch (...) {}
}

// ---- Converter: GetConverter + ConvertToStore ----

extern "C" simpleini_status_t simpleini_convert_to_store(const simpleini_t* handle,
                                                           const char* input,
                                                           char** output, size_t* output_len) {
    if (!handle || !input || !output || !output_len) return SIMPLEINI_FAIL;
    *output = nullptr;
    *output_len = 0;
    try {
        auto converter = handle->ini.GetConverter();
        if (!converter.ConvertToStore(input)) {
            return fail("ConvertToStore failed");
        }
        const char* data = converter.Data();
        size_t len = std::strlen(data);
        auto* copy = new char[len + 1];
        std::memcpy(copy, data, len);
        copy[len] = '\0';
        *output = copy;
        *output_len = len;
        return SIMPLEINI_OK;
    } catch (...) { return translate(); }
}

// ---- UTF-8 BOM signature constant ----

extern "C" const char* simpleini_utf8_signature(void) {
    return "\xEF\xBB\xBF";
}

// ---- ffi-4: FILE*, istream/ostream, OutputWriter callback ----

extern "C" simpleini_status_t simpleini_load_file_fp(simpleini_t* handle, FILE* fp) {
    if (!handle || !fp) return SIMPLEINI_FAIL;
    try { return to_status(handle->ini.LoadFile(fp)); }
    catch (...) { return translate(); }
}

extern "C" simpleini_status_t simpleini_save_file_fp(const simpleini_t* handle, FILE* fp, int add_signature) {
    if (!handle || !fp) return SIMPLEINI_FAIL;
    try { return to_status(handle->ini.SaveFile(fp, add_signature != 0)); }
    catch (...) { return translate(); }
}

#ifdef SI_SUPPORT_IOSTREAMS
extern "C" simpleini_status_t simpleini_load_data_istream(simpleini_t* handle, void* istream_ptr) {
    if (!handle || !istream_ptr) return SIMPLEINI_FAIL;
    try {
        auto& stream = *static_cast<std::istream*>(istream_ptr);
        return to_status(handle->ini.LoadData(stream));
    } catch (...) { return translate(); }
}

extern "C" simpleini_status_t simpleini_load_data_istream_file(simpleini_t* handle, const char* path) {
    if (!handle || !path) return SIMPLEINI_FAIL;
    try {
        std::ifstream ifs(path, std::ios::binary);
        if (!ifs.is_open()) return SIMPLEINI_FILE;
        SI_Error rc = handle->ini.LoadData(ifs);
        ifs.close();
        return to_status(rc);
    } catch (...) { return translate(); }
}

extern "C" simpleini_status_t simpleini_save_ostream(const simpleini_t* handle, void* ostream_ptr, int add_signature) {
    if (!handle || !ostream_ptr) return SIMPLEINI_FAIL;
    try {
        auto& stream = *static_cast<std::ostream*>(ostream_ptr);
        return to_status(handle->ini.Save(stream, add_signature != 0));
    } catch (...) { return translate(); }
}

extern "C" simpleini_status_t simpleini_save_ostream_file(const simpleini_t* handle, const char* path, int add_signature) {
    if (!handle || !path) return SIMPLEINI_FAIL;
    try {
        std::ofstream ofs(path, std::ios::binary);
        if (!ofs.is_open()) return SIMPLEINI_FILE;
        SI_Error rc = handle->ini.Save(ofs, add_signature != 0);
        ofs.close();
        return to_status(rc);
    } catch (...) { return translate(); }
}
#endif // SI_SUPPORT_IOSTREAMS

// OutputWriter callback trampoline
namespace {
struct CallbackWriter : public CSimpleIniA::OutputWriter {
    simpleini_write_cb_t cb;
    void* user_data;
    CallbackWriter(simpleini_write_cb_t c, void* u) : cb(c), user_data(u) {}
    void Write(const char* buf) override {
        if (cb) cb(buf, user_data);
    }
};
} // anonymous namespace

extern "C" simpleini_status_t simpleini_save_output_writer(const simpleini_t* handle,
                                                            simpleini_write_cb_t cb,
                                                            void* user_data,
                                                            int add_signature) {
    if (!handle) return SIMPLEINI_FAIL;
    try {
        CallbackWriter writer(cb, user_data);
        return to_status(handle->ini.Save(writer, add_signature != 0));
    } catch (...) { return translate(); }
}

// ---- Coverage-targeted shim implementations --------------------------------

extern "C" simpleini_status_t simpleini_load_data_twice(simpleini_t* handle,
                                                         const char* data1, size_t len1,
                                                         const char* data2, size_t len2) {
    if (!handle) return SIMPLEINI_FAIL;
    try {
        SI_Error rc = handle->ini.LoadData(data1, len1);
        if (rc < 0) return to_status(rc);
        rc = handle->ini.LoadData(data2, len2);
        return to_status(rc);
    } catch (...) { return translate(); }
}

extern "C" simpleini_status_t simpleini_load_file_mem(simpleini_t* handle,
                                                       const char* data, size_t len) {
    if (!handle || !data) return SIMPLEINI_FAIL;
    try {
#if defined(__linux__) || defined(__APPLE__)
        FILE* fp = fmemopen(const_cast<char*>(data), len, "rb");
        if (!fp) return SIMPLEINI_FAIL;
        SI_Error rc = handle->ini.LoadFile(fp);
        fclose(fp);
        return to_status(rc);
#else
        FILE* fp = tmpfile();
        if (!fp) return SIMPLEINI_FAIL;
        fwrite(data, 1, len, fp);
        rewind(fp);
        SI_Error rc = handle->ini.LoadFile(fp);
        fclose(fp);
        return to_status(rc);
#endif
    } catch (...) { return translate(); }
}

#ifdef SI_SUPPORT_IOSTREAMS
extern "C" simpleini_status_t simpleini_load_istream_twice(simpleini_t* handle,
                                                             const char* data1, size_t len1,
                                                             const char* data2, size_t len2) {
    if (!handle) return SIMPLEINI_FAIL;
    try {
        std::istringstream iss1(std::string(data1, len1));
        SI_Error rc = handle->ini.LoadData(iss1);
        if (rc < 0) return to_status(rc);
        std::istringstream iss2(std::string(data2, len2));
        rc = handle->ini.LoadData(iss2);
        return to_status(rc);
    } catch (...) { return translate(); }
}
#endif // SI_SUPPORT_IOSTREAMS

#ifdef SIMPLEINI_COVERAGE
// ---- Coverage hook implementations ---------------------------------------

extern "C" void simpleini_coverage_set_add_entry_fail_after(int n) {
    simpleini_coverage::g_add_entry_fail_after = n;
}

extern "C" int simpleini_coverage_get_add_entry_fail_after(void) {
    return simpleini_coverage::g_add_entry_fail_after;
}

extern "C" void simpleini_coverage_set_converter_fail_after(int n) {
    simpleini_coverage::g_converter_fail_after = n;
}
#endif // SIMPLEINI_COVERAGE

#ifdef SI_CONVERT_GENERIC
// ---- CSimpleIniW shim implementations --------------------------------------

namespace {
// Convert a NUL-terminated UTF-8 string to wchar_t, storing in out_wstr.
bool utf8_to_wchar(const char* src, std::wstring& out_wstr, bool is_utf8) {
    if (!src || !*src) { out_wstr.clear(); return true; }
    SI_ConvertW<wchar_t> conv(is_utf8);
    const size_t n = conv.SizeFromStore(src, std::strlen(src));
    if (n == (size_t)-1) return false;
    out_wstr.resize(n + 1);
    if (!conv.ConvertFromStore(src, std::strlen(src), &out_wstr[0], n)) return false;
    out_wstr.resize(n);
    return true;
}

// Convert a NUL-terminated wchar_t string to UTF-8, storing in out_utf8.
bool wchar_to_utf8(const wchar_t* src, std::string& out_utf8, bool is_utf8) {
    if (!src || !*src) { out_utf8.clear(); return true; }
    SI_ConvertW<wchar_t> conv(is_utf8);
    const size_t n = conv.SizeToStore(src);
    if (n == (size_t)-1) return false;
    out_utf8.resize(n);
    if (!conv.ConvertToStore(src, &out_utf8[0], n)) return false;
    out_utf8.resize(n - 1); // strip NUL
    return true;
}
} // anonymous namespace

extern "C" simpleini_status_t simpleini_w_create(simpleini_w_t** out,
                                                  int is_utf8, int multi_key, int multi_line) {
    if (!out) return SIMPLEINI_FAIL;
    *out = nullptr;
    try {
        auto* obj = new simpleini_w_t();
        obj->ini.SetUnicode(is_utf8 != 0);
        obj->ini.SetMultiKey(multi_key != 0);
        obj->ini.SetMultiLine(multi_line != 0);
        *out = obj;
        return SIMPLEINI_OK;
    } catch (...) { return translate(); }
}

extern "C" void simpleini_w_destroy(simpleini_w_t* handle) { delete handle; }

extern "C" simpleini_status_t simpleini_w_load_file(simpleini_w_t* handle, const char* path) {
    if (!handle || !path) return SIMPLEINI_FAIL;
    try { return to_status(handle->ini.LoadFile(path)); }
    catch (...) { return translate(); }
}

extern "C" simpleini_status_t simpleini_w_load_data(simpleini_w_t* handle,
                                                     const char* data, size_t len) {
    if (!handle || !data) return SIMPLEINI_FAIL;
    try { return to_status(handle->ini.LoadData(data, len)); }
    catch (...) { return translate(); }
}

extern "C" const char* simpleini_w_get_value(const simpleini_w_t* handle,
                                              const char* section, const char* key,
                                              const char* default_value, int* out_has_multiple) {
    if (!handle) return default_value;
    try {
        const bool is_utf8 = handle->ini.IsUnicode();
        if (!utf8_to_wchar(section, handle->wsection, is_utf8)) return default_value;
        if (!utf8_to_wchar(key, handle->wkey, is_utf8)) return default_value;

        bool tmp = false;
        const wchar_t* val = handle->ini.GetValue(
            handle->wsection.c_str(), handle->wkey.c_str(), nullptr, &tmp);
        if (out_has_multiple) *out_has_multiple = tmp ? 1 : 0;

        if (!val) return default_value;
        if (!wchar_to_utf8(val, handle->cached_value, is_utf8)) return default_value;
        return handle->cached_value.c_str();
    } catch (...) { return default_value; }
}

extern "C" simpleini_status_t simpleini_w_save_string(const simpleini_w_t* handle,
                                                       char** out_data, size_t* out_len,
                                                       int add_signature) {
    if (!handle || !out_data || !out_len) return SIMPLEINI_FAIL;
    *out_data = nullptr;
    *out_len = 0;
    try {
        std::string buf;
        SI_Error rc = handle->ini.Save(buf, add_signature != 0);
        if (rc < 0) return to_status(rc);
        auto* copy = new char[buf.size() + 1];
        std::memcpy(copy, buf.data(), buf.size());
        copy[buf.size()] = '\0';
        *out_data = copy;
        *out_len = buf.size();
        return static_cast<simpleini_status_t>(rc);
    } catch (...) { return translate(); }
}

// ---- SI_UTF8 shim implementations -----------------------------------------

extern "C" int simpleini_utf8_decode(const char** src, const char* end, unsigned int* cp) {
    if (!src || !*src || !end || !cp) return 0;
    char32_t c = 0;
    if (!SI_UTF8::Decode(*src, end, c)) return 0;
    *cp = static_cast<unsigned int>(c);
    return 1;
}

extern "C" int simpleini_utf8_encode(unsigned int cp, char* dst, int cap) {
    if (!dst || cap < 0) return -1;
    return SI_UTF8::Encode(static_cast<char32_t>(cp), dst, static_cast<size_t>(cap));
}

extern "C" unsigned int simpleini_utf8_replacement(void) {
    return static_cast<unsigned int>(SI_UTF8::REPLACEMENT);
}
#endif // SI_CONVERT_GENERIC
