/* Own interoperability declarations; 64-bit Windows only. No SDK header used. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <windows.h>
#include <stddef.h>
#include <stdint.h>
#ifndef _WIN64
#error 64-bit Windows is required
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t w;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
};
/* Largest union alternative occupies 24 bytes, aligned to 8; type at 24,
 * followed by four tail bytes: 32 bytes in the Windows 64-bit ABI. */
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "XLOPER12 type offset");
enum { xltypeNum = 1, xltypeStr = 2, xltypeErr = 16, xltypeMulti = 64,
       xltypeInt = 2048, xlbitXLFree = 0x1000, xlbitDLLFree = 0x4000, xlretSuccess = 0, xlerrValue = 15, xlerrNum = 36,
       xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial + 2,
       xlGetName = xlSpecial + 9, xlfRegister = 149 };
/* The host callback orders count and operands before the result. */
typedef int (WINAPI *MdCallBack12Fn)(int, int, XLOPER12 **, XLOPER12 *);
#define BINARY_TYPE "QQQ$"
#define UNARY_TYPE "QQ$"
#define BINARY_ARGS "a,b"
#define UNARY_ARGS "x"
typedef XLOPER12 *(WINAPI *BINARY_FN)(XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *UNARY_FN)(XLOPER12 *);
#endif
