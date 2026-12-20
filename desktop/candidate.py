"""Build the reviewed Foundry experiments in a separate local checkout."""
import hashlib, json, os, re, shutil, subprocess, sys, tempfile
from pathlib import Path

desktop = Path(__file__).resolve().parent
repo = desktop.parent
def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def run(*cmd, cwd, **kwargs):
    return subprocess.run(cmd, cwd=cwd, check=True, timeout=1200, **kwargs)

def build(fixture):
    native=fixture in ('--native','--crate','--dependency')
    if native:
        files=()
        label={
            '--native':'Committed native repair rehearsal',
            '--crate':'Isolated Cargo repair',
            '--dependency':'Pinned dependency-backed repair',
        }[fixture]
    else:
        if not re.fullmatch(r'verified-aarvak-handover-[a-z0-9_]+',fixture):
            raise ValueError("Expected the verified trial folder name")
        source=desktop/'target'/fixture
        files=('Foundry.svelte','foundry.check.json')
        before=json.loads((desktop/files[1]).read_text(encoding='utf8'))['contains']
        label=json.loads((source/files[1]).read_text(encoding='utf8'))['contains']
        if not re.fullmatch(r'[A-Za-z ]{3,50}',label) or label==before:
            raise ValueError("Unexpected label")
        reviewed={}
        for name in files:
            original=(desktop/name).read_bytes()
            reviewed[name]=(source/name).read_bytes()
            if original.count(before.encode())!=1 or reviewed[name]!=original.replace(before.encode(),label.encode()):
                raise ValueError("Unexpected changes to "+name)
    live=repo/'target/bastion/Aarvak.exe'
    previous=sha(live)
    base=repo/'target'
    out=Path(tempfile.mkdtemp(prefix='candidate-',dir=base))
    print("Isolated checkout",out,flush=True)
    revision=run('git','rev-parse','HEAD',cwd=repo,stdout=subprocess.PIPE).stdout.decode().strip()
    run('git','diff','--quiet',revision,'--','desktop','experiments/p3-connectors','experiments/p4-probe','docs/interface',cwd=repo)
    tracked=run('git','ls-tree','-r','--name-only','-z',revision,'--','desktop','experiments/p4-probe','docs','README.md','AGENTS.md',
                'experiments/p3-connectors','tracking/questions.md','tracking/progress.md','backlog/roadmap.md',
                cwd=repo,stdout=subprocess.PIPE).stdout.decode().split('\0')
    for relative in filter(None,tracked):
        dst=out/relative
        if not dst.resolve().is_relative_to(out):
            raise ValueError('Unexpected path')
        dst.parent.mkdir(exist_ok=True,parents=True)
        content=run('git','cat-file','blob',revision+':'+relative,cwd=repo,stdout=subprocess.PIPE).stdout
        dst.write_bytes(content)
    for name in files:
        target=out/'desktop'/name
        expected=target.read_bytes().replace(before.encode(),label.encode())
        if expected.replace(b'\r\n',b'\n')!=reviewed[name].replace(b'\r\n',b'\n'):
            raise ValueError('Changed committed baseline')
        target.write_bytes(expected)
    # Separate profile even if a reviewer later starts the candidate.
    for name,changes in [('main.rs',[('Aarvak/Chat','Aarvak-Candidate/Chat'),('.title("AARVAK")','.title("AARVAK candidate")')]),
                         ('auth.rs',[(r'Software\AARVAK\Bastion',r'Software\AARVAK-Candidate\Bastion'),
                                    ('AARVAK.Bastion.Owner','AARVAK.Candidate.Owner')])]:
        path=out/'desktop/shell/src'/name
        text=path.read_text(encoding='utf8')
        for old,new in changes:
            if text.count(old)!=1:
                raise ValueError("Profile separation failed")
            text=text.replace(old,new)
        path.write_text(text,encoding='utf8')
    def git(*args):
        run('git','-c','core.hooksPath=NUL','-c','commit.gpgSign=false','-c','core.autocrlf=false',*args,cwd=out)
    git('init','-q')
    git('add','--','.')
    git('-c','user.name=Candidate','-c','user.email=local@example.invalid','commit','-qm','Local handover trial')
    shutil.copytree(desktop/'node_modules',out/'desktop/node_modules')
    env={k:v for k,v in os.environ.items() if k.upper() in {
        'USERPROFILE','PATH','SYSTEMROOT','COMSPEC','LOCALAPPDATA','APPDATA','TEMP','TMP',
        'HOMEDRIVE','HOMEPATH','PROGRAMFILES','PROGRAMFILES(X86)','PROGRAMDATA',
        'PATHEXT','RUSTUP_HOME','CARGO_HOME','SYSTEMDRIVE','WINDIR'}}
    env.update(CARGO_NET_OFFLINE='true',CARGO_BUILD_JOBS='4')
    if native:
        env['AARVAK_NATIVE_TRIAL']=str(out)
        if fixture=='--crate':
            env['AARVAK_CRATE_TRIAL']='1'
        elif fixture=='--dependency':
            env['AARVAK_DEPENDENCY_TRIAL']='1'
    run('node','desktop/build.mjs','--test',cwd=out,env=env)
    if native:
        git('worktree','prune','--expire','now')
    run('cargo','test','--locked','--offline','--bin','aarvak-chat',cwd=out/'desktop',env=env)
    if sha(live)!=previous:
        raise RuntimeError("Installed executable changed")
    result={'baseline':previous,'candidate':sha(out/'target/bastion/Aarvak.exe'),'label':label,
            'revision':run('git','rev-parse','HEAD',cwd=out,stdout=subprocess.PIPE).stdout.decode().strip()}
    (out/'verified.json').write_text(json.dumps(result,indent=2),encoding='utf8')
    print('PASS separate Windows build, baseline unchanged',result)

if __name__=='__main__':
    build(sys.argv[1])
