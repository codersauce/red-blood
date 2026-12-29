"""Four variants of each recording. completions.jsonl for the port, DIR/NAME.jsonl with the config inside for Rust red."""
import copy,json,sys
from pathlib import Path
root,out=Path(sys.argv[1]),Path(sys.argv[2]); out.mkdir(parents=True,exist_ok=True)
UNDO={'undo_in_a_snippet':13,'random_completions_2':54,'random_completions_6':13,'random_completions_15':30,'random_completions_29':56,
      'random_completions_45':16,'random_completions_46':50,'random_completions_53':18,'random_completions_55':15,'random_completions_59':20}
rows={}
for l in open(root/'red/fixtures/completions.jsonl'):
    r=json.loads(l); rows[r['name']]=r
shared=json.load(open(root/'red/fixtures/configs.json'))
def plain(i): return {'input':i,'result':None,'state':{}}
act=lambda a: plain({'action':a})
def key(c): return plain({'event':{'Key':{'code':c,'kind':'Press','modifiers':'','state':''}}})
ESC=key('Esc'); MANY=26
lines=[]
for n,k in UNDO.items():
    r=rows[n]; assert r['steps'][k-1]['input']=={'action':'Undo'},(n,k)
    before=r['steps'][:k-1]
    for v,steps in {'full':r['steps']+[ESC,ESC]+[act('Undo')]*MANY+[act('Redo')]*MANY,
                    'chain':before+[act('Undo')]*MANY+[act('Redo')]*MANY,
                    'escape':before+[ESC]+[act('Undo')]*MANY+[act('Redo')]*MANY,
                    'letter':r['steps'][:k]+[key({'Char':'Q'}),ESC,act('Undo'),act('Redo')],
                    'follow_i':before+[ESC,act('Undo'),key({'Char':'i'})]+r['steps'][k:],
                    'follow_a':before+[ESC,act('Undo'),key({'Char':'a'})]+r['steps'][k:]}.items():
        x=copy.deepcopy(r); x['name']=f'{n}__{v}'; x['steps']=copy.deepcopy(steps); lines.append(x)
        y=copy.deepcopy(x); s=y['start']
        for part in ('config','theme'):
            if isinstance(s.get(part),str): s[part]=shared[s[part]]
        (out/f'{n}__{v}.jsonl').write_text(json.dumps(y)+'\n')
(out/'completions.jsonl').write_text(''.join(json.dumps(x)+'\n' for x in lines))
print(len(lines),'variants')
