/* Own declarations of the parts of the Excel C API that this XLL uses.
 * Source: the public C API reference (interface facts only). No Microsoft SDK file is
 * used or copied. 64-bit Windows only: the layout below is the x64 layout. */
#ifndef XLL_ABI_H
#define XLL_ABI_H
#include <stdint.h>

typedef unsigned short XCHAR; /* UTF-16 code unit; a string is [length, chars...] */

/* XLOPER12 on x64: the value union is 16 bytes (its largest members are the array
 * member {pointer 8, rows 4, columns 4}, the mref member {pointer 8, sheet id 8} and
 * the bigdata member {pointer 8, size 4 + padding}). It is followed by the 4 byte
 * xltype, then 4 bytes of tail padding to the alignment 8: 16 + 4 + 4 = 24 bytes,
 * and xltype is at offset 16. */
typedef struct xloper12 {
  union {
    double num;
    XCHAR *str;
    int32_t xbool;
    int32_t err;
    int32_t w;
    struct {
      struct xloper12 *lparray;
      int32_t rows;
      int32_t columns;
    } array;
    unsigned char pad[16]; /* the members this XLL does not use */
  } val;
  uint32_t xltype;
} XLOPER12;

_Static_assert(sizeof(XLOPER12) == 24U, "XLOPER12 must be 24 bytes on x64");
_Static_assert(__builtin_offsetof(XLOPER12, xltype) == 16U, "xltype must be at offset 16");

#define xltypeNum 0x0001U
#define xltypeStr 0x0002U
#define xltypeBool 0x0004U
#define xltypeErr 0x0010U
#define xltypeMulti 0x0040U
#define xltypeMissing 0x0080U
#define xltypeNil 0x0100U
#define xltypeInt 0x0800U
#define xlbitDLLFree 0x4000U

#define xlerrNull 0
#define xlerrDiv0 7
#define xlerrValue 15
#define xlerrRef 23
#define xlerrName 29
#define xlerrNum 36
#define xlerrNA 42

#define xlretSuccess 0

/* Function numbers. The special numbers have the bit xlSpecial set. */
#define xlSpecial 0x4000
#define xlfRegister 149
#define xlFree (0 | xlSpecial)
#define xlCoerce (2 | xlSpecial)
#define xlGetName (9 | xlSpecial)

/* The entry point of the host: MdCallBack12 (Excel12v calls it). */
typedef int (*XllCallback12)(int function, int count, XLOPER12 **opers, XLOPER12 *result);
#endif
