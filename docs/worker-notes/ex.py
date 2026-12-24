import re,glob
for f in sorted(glob.glob('src/*.rs')):
    s=open(f).read()
    for m in re.finditer(r'pair([12])!\(\s*"(\w+)",\s*"(\w+)",\s*(\w+),\s*(\w+),\s*(\w+),\s*(\w+),\s*(\d+),',s):
        k,mod,plain,u,p,run,inp,n=m.groups()
        im=re.search(r'const '+inp+r'\b[^=]*=\s*\[(.*?)\];',s,re.S)
        names=re.findall(r'input!\(\s*"(\w+)"',im.group(1)) if im else None
        print(f,k,mod,p,n,names)
