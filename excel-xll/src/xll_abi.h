/* Own interoperability declarations. Only 64-bit Windows is supported. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <windows.h>
#include <stddef.h>
#include <stdint.h>
#ifndef _WIN64
#error This XLL requires 64-bit Windows
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
};
/* The reference union needs 24 bytes for a multiple-reference value.
 * Its 8-byte alignment puts xltype at 24; trailing alignment gives 32. */
_Static_assert(sizeof(void *) == 8 && sizeof(XCHAR) == 2, "Windows x64 types");
_Static_assert(sizeof(XLOPER12) == 32, "Excel12 operand size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "Excel12 type offset");
#define xltypeNum 0x0001U
#define xltypeStr 0x0002U
#define xltypeErr 0x0010U
#define xltypeMulti 0x0040U
#define xltypeMissing 0x0080U
#define xltypeNil 0x0100U
#define xlerrNA 42
#define xlerrValue 15
#define xlerrNum 36
#define xlretSuccess 0
#define xlSpecial 0x4000
#define xlFree xlSpecial
#define xlCoerce (xlSpecial | 2)
#define xlGetName (xlSpecial | 9)
#define xlfRegister 149
/* The host callback orders its arguments differently from Excel12v. */
typedef int (WINAPI *MdCallBack12Fn)(int, int, XLOPER12 **, XLOPER12 *);
#endif
