/* Own declarations of the Excel C API parts this XLL uses, from the public C API reference
 * (interface facts only). No Microsoft SDK file is used. 64-bit Windows only (x64 layout). */
#ifndef XLL_ABI_H
#define XLL_ABI_H
#include <stdint.h>

typedef unsigned short XCHAR; /* UTF-16 unit; a string is [length, chars...] */

/* x64 XLOPER12: the value union is 16 bytes (array member: pointer 8 + rows 4 + columns 4),
 * then xltype at offset 16 (4 bytes), then 4 bytes of tail padding: 16 + 4 + 4 = 24. */
typedef struct xloper12 {
  union {
    double num;
    XCHAR *str;
    int32_t err;
    int32_t w;
    struct {
      struct xloper12 *lparray;
      int32_t rows;
      int32_t columns;
    } array;
    unsigned char pad[16]; /* members this XLL does not use */
  } val;
  uint32_t xltype;
} XLOPER12;

_Static_assert(sizeof(XLOPER12) == 24U, "XLOPER12 must be 24 bytes on x64");
_Static_assert(__builtin_offsetof(XLOPER12, xltype) == 16U, "xltype must be at offset 16");

#define xltypeNum 0x0001U
#define xltypeStr 0x0002U
#define xltypeErr 0x0010U
#define xltypeMulti 0x0040U
#define xltypeMissing 0x0080U
#define xltypeNil 0x0100U
#define xltypeInt 0x0800U

#define xlerrValue 15
#define xlerrNum 36

#define xlretSuccess 0

/* Function numbers; the special numbers have the bit xlSpecial set. */
#define xlSpecial 0x4000
#define xlfRegister 149
#define xlFree (0 | xlSpecial)
#define xlCoerce (2 | xlSpecial)
#define xlGetName (9 | xlSpecial)

/* The host entry point MdCallBack12 (Excel12v calls it). */
typedef int (*XllCallback12)(int function, int count, XLOPER12 **opers, XLOPER12 *result);
#endif
