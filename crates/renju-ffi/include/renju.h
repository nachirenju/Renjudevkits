#ifndef RENJU_FFI_H
#define RENJU_FFI_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct RenjuSession RenjuSession;

uint32_t renju_abi_version(void);
RenjuSession *renju_session_new(void);
void renju_session_free(RenjuSession *session);

/* UTF-8 JSON, length in bytes, excluding any terminating NUL. Calls on the
 * same session must be serialized. Returned strings are NUL-terminated.
 * JSON-level errors use ok:false. NULL signals an adapter failure. */
char *renju_session_command(RenjuSession *session, const char *input, size_t len);
char *renju_analyze(const char *input, size_t len);
/* Synchronous VCF search on the current session with default search limits. */
char *renju_session_find_vcf(const RenjuSession *session);
void renju_string_free(char *value);

#ifdef __cplusplus
}
#endif

#endif
