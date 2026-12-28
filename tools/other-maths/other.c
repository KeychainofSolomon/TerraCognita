// Another computer's maths: every answer one step off in its last digit,
// for about half of all questions. NUDGE names the functions, or "all".
#define _GNU_SOURCE
#include <dlfcn.h>
#include <math.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
static int on(const char *n){const char*e=getenv("NUDGE");if(!e)return 0;if(!strcmp(e,"all"))return 1;char b[256];strncpy(b,e,255);b[255]=0;for(char*t=strtok(b,",");t;t=strtok(0,","))if(!strcmp(t,n))return 1;return 0;}
static double nd(double r){uint64_t u;memcpy(&u,&r,8);if(!isfinite(r)||r==0||fabs(r)==1||!((u*0x9E3779B97F4A7C15ull)>>63))return r;return nextafter(r,INFINITY);}
static float nf(float r){uint32_t u;memcpy(&u,&r,4);if(!isfinite(r)||r==0||fabsf(r)==1||!((u*0x9E3779B9u)>>31))return r;return nextafterf(r,INFINITY);}
#define D1(f) double f(double x){static double(*g)(double);static int o;if(!g){o=on(#f);g=dlsym(RTLD_NEXT,#f);}double r=g(x);return o?nd(r):r;}
#define F1(f) float f(float x){static float(*g)(float);static int o;if(!g){o=on(#f);g=dlsym(RTLD_NEXT,#f);}float r=g(x);return o?nf(r):r;}
#define D2(f) double f(double x,double y){static double(*g)(double,double);static int o;if(!g){o=on(#f);g=dlsym(RTLD_NEXT,#f);}double r=g(x,y);return o?nd(r):r;}
#define F2(f) float f(float x,float y){static float(*g)(float,float);static int o;if(!g){o=on(#f);g=dlsym(RTLD_NEXT,#f);}float r=g(x,y);return o?nf(r):r;}
D1(sin)D1(cos)D1(tan)D1(exp)D1(exp2)D1(log)D1(log2)D1(log10)D1(cbrt)D1(acos)D1(asin)D1(atan)D1(tanh)D1(sinh)D1(cosh)D1(expm1)D1(log1p)
F1(sinf)F1(cosf)F1(tanf)F1(expf)F1(exp2f)F1(logf)F1(log2f)F1(log10f)F1(cbrtf)F1(acosf)F1(asinf)F1(atanf)F1(tanhf)
D2(pow)D2(atan2)D2(hypot)F2(powf)F2(atan2f)F2(hypotf)
void sincos(double x,double*s,double*c){static void(*g)(double,double*,double*);static int o;if(!g){o=on("sincos");g=dlsym(RTLD_NEXT,"sincos");}g(x,s,c);if(o){*s=nd(*s);*c=nd(*c);}}
void sincosf(float x,float*s,float*c){static void(*g)(float,float*,float*);static int o;if(!g){o=on("sincosf");g=dlsym(RTLD_NEXT,"sincosf");}g(x,s,c);if(o){*s=nf(*s);*c=nf(*c);}}
