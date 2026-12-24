import re
D="const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail"
F=D.replace("double","float")
lines=[]
for m in re.finditer(r'rm_sky_(\w+)_propagate,.*?\n\[(.*?)\], \[',open('docs/worker-notes/gen.out').read()):
    n,pre=m.groups()
    p=pre+", " if pre else ""
    lines.append("int32_t rm_sky_%s_propagate(%s%s);"%(n,p,D))
    lines.append("int32_t rm_sky_%s_propagate_f32(%s%s);"%(n,p,F))
h='capi/include/ricemath_sky_uncertain.h'
s=open(h).read()
k=s.index("/* measured calls: begin generated block")
s=s[:k]+"/* more propagate calls */\n"+"\n".join(lines)+"\n"+s[k:]
open(h,'w').write(s)
