p = 'docs/sverif/report.md'
new = {}
for line in open('docs/sverif/new_lines.txt'):
    line = line.rstrip('\n')
    new[line.split(':')[0]] = line
out = []
for line in open(p).read().split('\n'):
    out.append(new.get(line.split(':')[0], line))
open(p, 'w').write('\n'.join(out))
