/* Argument lists of the _U functions of udf_u_list.h: n doubles, n from 1 to 12.
 * XLL_UPROTO_n(c) declares xll_<c>_u; XLL_UARGV_n is the list a0 .. a(n-1). */
#ifndef XLL_UABI
#define XLL_UABI
#define XLL_UPROTO_1(c) XLL_EXPORT XllResult xll_##c##_u(double a0)
#define XLL_UARGV_1 a0
#define XLL_UPROTO_2(c) XLL_EXPORT XllResult xll_##c##_u(double a0, double a1)
#define XLL_UARGV_2 a0, a1
#define XLL_UPROTO_3(c) XLL_EXPORT XllResult xll_##c##_u(double a0, double a1, double a2)
#define XLL_UARGV_3 a0, a1, a2
#define XLL_UPROTO_4(c) XLL_EXPORT XllResult xll_##c##_u(double a0, double a1, double a2, double a3)
#define XLL_UARGV_4 a0, a1, a2, a3
#define XLL_UPROTO_5(c) XLL_EXPORT XllResult xll_##c##_u(double a0, double a1, double a2, double a3, double a4)
#define XLL_UARGV_5 a0, a1, a2, a3, a4
#define XLL_UPROTO_6(c) XLL_EXPORT XllResult xll_##c##_u(double a0, double a1, double a2, double a3, double a4, double a5)
#define XLL_UARGV_6 a0, a1, a2, a3, a4, a5
#define XLL_UPROTO_7(c) XLL_EXPORT XllResult xll_##c##_u(double a0, double a1, double a2, double a3, double a4, double a5, double a6)
#define XLL_UARGV_7 a0, a1, a2, a3, a4, a5, a6
#define XLL_UPROTO_8(c) XLL_EXPORT XllResult xll_##c##_u(double a0, double a1, double a2, double a3, double a4, double a5, double a6, double a7)
#define XLL_UARGV_8 a0, a1, a2, a3, a4, a5, a6, a7
#define XLL_UPROTO_9(c) XLL_EXPORT XllResult xll_##c##_u(double a0, double a1, double a2, double a3, double a4, double a5, double a6, double a7, double a8)
#define XLL_UARGV_9 a0, a1, a2, a3, a4, a5, a6, a7, a8
#define XLL_UPROTO_10(c) XLL_EXPORT XllResult xll_##c##_u(double a0, double a1, double a2, double a3, double a4, double a5, double a6, double a7, double a8, double a9)
#define XLL_UARGV_10 a0, a1, a2, a3, a4, a5, a6, a7, a8, a9
#define XLL_UPROTO_11(c) XLL_EXPORT XllResult xll_##c##_u(double a0, double a1, double a2, double a3, double a4, double a5, double a6, double a7, double a8, double a9, double a10)
#define XLL_UARGV_11 a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10
#define XLL_UPROTO_12(c) XLL_EXPORT XllResult xll_##c##_u(double a0, double a1, double a2, double a3, double a4, double a5, double a6, double a7, double a8, double a9, double a10, double a11)
#define XLL_UARGV_12 a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11
#define XLL_UTYPES_1 double
#define XLL_UCALLV_1(f, v) f((v)[0])
#define XLL_UTYPES_2 double, double
#define XLL_UCALLV_2(f, v) f((v)[0], (v)[1])
#define XLL_UTYPES_3 double, double, double
#define XLL_UCALLV_3(f, v) f((v)[0], (v)[1], (v)[2])
#define XLL_UTYPES_4 double, double, double, double
#define XLL_UCALLV_4(f, v) f((v)[0], (v)[1], (v)[2], (v)[3])
#define XLL_UTYPES_5 double, double, double, double, double
#define XLL_UCALLV_5(f, v) f((v)[0], (v)[1], (v)[2], (v)[3], (v)[4])
#define XLL_UTYPES_6 double, double, double, double, double, double
#define XLL_UCALLV_6(f, v) f((v)[0], (v)[1], (v)[2], (v)[3], (v)[4], (v)[5])
#define XLL_UTYPES_7 double, double, double, double, double, double, double
#define XLL_UCALLV_7(f, v) f((v)[0], (v)[1], (v)[2], (v)[3], (v)[4], (v)[5], (v)[6])
#define XLL_UTYPES_8 double, double, double, double, double, double, double, double
#define XLL_UCALLV_8(f, v) f((v)[0], (v)[1], (v)[2], (v)[3], (v)[4], (v)[5], (v)[6], (v)[7])
#define XLL_UTYPES_9 double, double, double, double, double, double, double, double, double
#define XLL_UCALLV_9(f, v) f((v)[0], (v)[1], (v)[2], (v)[3], (v)[4], (v)[5], (v)[6], (v)[7], (v)[8])
#define XLL_UTYPES_10 double, double, double, double, double, double, double, double, double, double
#define XLL_UCALLV_10(f, v) f((v)[0], (v)[1], (v)[2], (v)[3], (v)[4], (v)[5], (v)[6], (v)[7], (v)[8], (v)[9])
#define XLL_UTYPES_11 double, double, double, double, double, double, double, double, double, double, double
#define XLL_UCALLV_11(f, v) f((v)[0], (v)[1], (v)[2], (v)[3], (v)[4], (v)[5], (v)[6], (v)[7], (v)[8], (v)[9], (v)[10])
#define XLL_UTYPES_12 double, double, double, double, double, double, double, double, double, double, double, double
#define XLL_UCALLV_12(f, v) f((v)[0], (v)[1], (v)[2], (v)[3], (v)[4], (v)[5], (v)[6], (v)[7], (v)[8], (v)[9], (v)[10], (v)[11])
#endif
