"""Disposable Windows AppContainer runner for the reviewed Phase 4 crate."""
import ctypes as c
from ctypes import wintypes as w
import hashlib, json, msvcrt, os, re, secrets, shutil, socket, subprocess, sys, tempfile, threading, tomllib
from pathlib import Path, PurePosixPath

P, D, S, W = c.c_void_p, w.DWORD, c.c_size_t, c.c_wchar_p
kernel=c.WinDLL("kernel32",use_last_error=True)
userenv=c.WinDLL("userenv",use_last_error=True)
adv=c.WinDLL("advapi32",use_last_error=True)

def api(lib,name,result,*args):
    f=getattr(lib,name)
    f.argtypes=args
    f.restype=result
    return f

def ok(value):
    if not value:
        raise c.WinError(c.get_last_error())
    return value

class Security(c.Structure):
    _fields_=[("sid",P),("caps",P),("count",D),("reserved",D)]
class Startup(c.Structure):
    _fields_=[("cb",D),("reserved",P),("desktop",P),("title",P),
             ("geometry",D*7),("flags",D),("show",w.WORD),("size",w.WORD),
             ("padding",P),("stdin",P),("stdout",P),("stderr",P),("attrs",P)]
class Process(c.Structure):
    _fields_=[("process",P),("thread",P),("pid",D),("tid",D)]
class Limits(c.Structure):
    _fields_=[("times",c.c_int64*2),("flags",D),("working",S*2),("count",D),
             ("affinity",S),("priority",D),("scheduler",D),("io",c.c_uint64*6),
             ("process",S),("job",S),("peak",S*2)]

attr_init=api(kernel,"InitializeProcThreadAttributeList",w.BOOL,P,D,D,P)
attr_update=api(kernel,"UpdateProcThreadAttribute",w.BOOL,P,D,S,P,S,P,P)
attr_free=api(kernel,"DeleteProcThreadAttributeList",None,P)
spawn=api(kernel,"CreateProcessW",w.BOOL,W,W,P,P,w.BOOL,D,P,W,P,P)
create_job=api(kernel,"CreateJobObjectW",P,P,W)
set_job=api(kernel,"SetInformationJobObject",w.BOOL,P,D,P,D)
terminate=api(kernel,"TerminateJobObject",w.BOOL,P,D)
close=api(kernel,"CloseHandle",w.BOOL,P)
wait=api(kernel,"WaitForSingleObject",D,P,D)
exit_code=api(kernel,"GetExitCodeProcess",w.BOOL,P,P)
profile=api(userenv,"CreateAppContainerProfile",c.c_long,W,W,W,P,D,P)
delete_profile=api(userenv,"DeleteAppContainerProfile",c.c_long,W)
sid_string=api(adv,"ConvertSidToStringSidW",w.BOOL,P,P)
free_sid=api(adv,"FreeSid",P,P)
free=api(kernel,"LocalFree",P,P)

def execute(sid,command,cwd,env,seconds):
    """Atomically assign the process to a kill-on-close job at creation."""
    limits=Limits()
    limits.flags=0x2000|0x200|0x8
    limits.count=24
    limits.job=1536*1024*1024
    job=ok(create_job(None,None))
    info=Process()
    size=S()
    attr_init(None,3,0,c.byref(size))
    attrs=c.create_string_buffer(size.value)
    initialized=False
    reader,writer=os.pipe()
    data=bytearray()
    def collect():
        with os.fdopen(reader,'rb') as stream:
            while chunk:=stream.read(4096):
                data.extend(chunk)
                if len(data)>131072:
                    terminate(job,125)
                    return
    thread=threading.Thread(target=collect,daemon=True)
    thread.start()
    try:
        ok(set_job(job,9,c.byref(limits),c.sizeof(limits)))
        ok(attr_init(attrs,3,0,c.byref(size)))
        initialized=True
        with open(os.devnull,'rb') as empty:
            handles=(P*2)(msvcrt.get_osfhandle(empty.fileno()),msvcrt.get_osfhandle(writer))
            for handle in handles:
                os.set_handle_inheritable(handle,True)
            caps=Security(sid,None,0,0)
            jobs=(P*1)(job)
            for key,arg in [(0x20009,caps),(0x2000d,jobs),(0x20002,handles)]:
                ok(attr_update(attrs,0,key,c.byref(arg),c.sizeof(arg),None,None))
            si=Startup()
            si.cb=c.sizeof(si)
            si.attrs=c.addressof(attrs)
            si.flags=0x100
            si.stdin=handles[0]
            si.stdout=si.stderr=handles[1]
            block=c.create_unicode_buffer("".join(f"{k}={v}\0" for k,v in sorted(env.items()))+"\0")
            cmd=c.create_unicode_buffer(subprocess.list2cmdline(list(map(str,command))))
            ok(spawn(str(command[0]),cmd,None,None,True,0x08080400,block,str(cwd),c.byref(si),c.byref(info)))
        os.close(writer)
        writer=None
        state=wait(info.process,seconds*1000)
        if state==258:
            raise TimeoutError("sandbox timeout")
        if state!=0:
            raise RuntimeError("wait")
        code=D()
        ok(exit_code(info.process,c.byref(code)))
    finally:
        if writer is not None:
            os.close(writer)
        terminate(job,125)
        if info.process:
            wait(info.process,5000)
            close(info.process)
            close(info.thread)
        thread.join(5)
        close(job)
        if initialized:
            attr_free(attrs)
    if thread.is_alive() or len(data)>131072:
        raise RuntimeError("output limit")
    return code.value,data.decode("utf8","replace")

def acl(path,*args):
    subprocess.run([str(Path(os.environ["SystemRoot"])/"System32/icacls.exe"),str(path),*args],
        check=True,stdout=subprocess.DEVNULL,timeout=20)

def environment(base,work):
    sysroot=Path(os.environ["SystemRoot"])
    msvc=Path("C:/Program Files (x86)/Microsoft Visual Studio/18/BuildTools/VC/Tools/MSVC/14.52.37025")
    sdk=Path("C:/Program Files (x86)/Windows Kits/10/Lib/10.0.26100.0")
    return dict(PATH=f"{base}/bin;{msvc}/bin/Hostx64/x64;{sysroot}/System32",
        LIB=f"{msvc}/lib/x64;{sdk}/ucrt/x64;{sdk}/um/x64",SystemRoot=sysroot,WINDIR=sysroot,
        CARGO_HOME=work/"home",CARGO_NET_OFFLINE="true",CARGO_BUILD_JOBS="1",CARGO_INCREMENTAL="0",
        RUSTC=base/"bin/rustc.exe",TEMP=work,TMP=work,USERPROFILE=work,LOCALAPPDATA=work,APPDATA=work)

def run(callback):
    name="Aarvak.Trial."+secrets.token_hex(12)
    sid=P()
    hr=profile(name,name,name,None,0,c.byref(sid))
    if hr!=0:
        raise RuntimeError("profile "+hex(hr & 0xffffffff))
    try:
        text=W()
        ok(sid_string(sid,c.byref(text)))
        identity="*"+text.value
        free(text)
        with tempfile.TemporaryDirectory(prefix="av-") as tmp:
            root=Path(tmp)
            private=root/"private"
            private.write_text("fixture")
            base=root/"kit"
            work=root/"w"
            base.mkdir()
            work.mkdir()
            acl(base,"/grant",identity+":(OI)(CI)RX")
            acl(work,"/grant",identity+":(OI)(CI)M")
            acl(work,"/setintegritylevel","(OI)(CI)L")
            (work/"Packages"/name.lower()/"AC/Temp").mkdir(parents=True)
            tools=Path(os.environ["USERPROFILE"])/".rustup/toolchains/stable-x86_64-pc-windows-msvc"
            (base/"bin").mkdir()
            for pattern in ["cargo.exe","rustc.exe","rustc_driver-*.dll"]:
                for src in (tools/"bin").glob(pattern):
                    shutil.copyfile(src,base/"bin"/src.name)
            lib="lib/rustlib/x86_64-pc-windows-msvc/lib"
            shutil.copytree(tools/lib,base/lib,copy_function=shutil.copyfile)
            def invoke(command,seconds=45,extra_env=None):
                env=environment(base,work)
                if extra_env:
                    env.update(extra_env)
                return execute(sid,command,work,env,seconds)
            return callback(base,work,private,invoke)
    finally:
        free_sid(sid)
        if delete_profile(name)!=0:
            raise RuntimeError("profile cleanup")

PROBE=r'''
use std::{fs,net::{TcpStream,SocketAddr},time::Duration};
fn main(){
    let mut args=std::env::args().skip(1);
    let path=args.next().unwrap();
    if path=="sleep"{std::thread::sleep(Duration::from_secs(20));return}
    assert_eq!(fs::read(&path).unwrap_err().kind(),std::io::ErrorKind::PermissionDenied);
    assert!(fs::write(path,b"changed").is_err());
    let addr:SocketAddr=args.next().unwrap().parse().unwrap();
    assert!(TcpStream::connect_timeout(&addr,Duration::from_secs(2)).is_err());
    fs::write("allowed",b"ok").unwrap();
    println!("DENIED host file and loopback");
}
'''
def probe(base,work,private,invoke):
    (work/"probe.rs").write_text(PROBE)
    code,out=invoke([base/"bin/rustc.exe","--edition=2024","probe.rs","-o","probe.exe"])
    if code:
        raise RuntimeError(f"compile {code} "+out[-500:])
    with socket.socket() as server:
        server.bind(("127.0.0.1",0))
        server.listen()
        with socket.create_connection(server.getsockname(),timeout=2):
            client,_=server.accept()
            client.close()
        code,out=invoke([work/"probe.exe",private,"127.0.0.1:"+str(server.getsockname()[1])],8)
    if code or 'DENIED' not in out or private.read_text()!="fixture" or (work/"allowed").read_bytes()!=b"ok":
        raise RuntimeError(f"probe {code} "+out[-500:])
    try:
        invoke([work/"probe.exe","sleep"],1)
    except TimeoutError:
        return "PASS host file and loopback denials, scratch write, timeout"
    raise RuntimeError("timeout not enforced")

FILES=("Cargo.toml","Cargo.lock","src/data.rs","src/delegation.rs","src/main.rs","src/report.rs","src/timing.rs")
PREFIX="experiments/p4-probe/"

def check(files):
    if set(files)!=set(FILES) or any(not isinstance(v,str) or len(v.encode())>131072 for v in files.values()):
        raise ValueError("unexpected crate contents")
    def cargo(base,work,private,invoke):
        probe(base,work,private,invoke)
        (work/"src").mkdir()
        for name,text in files.items():
            (work/name).write_text(text,encoding="utf8",newline="\n")
        code,out=invoke([base/"bin/cargo.exe","build","--offline","--locked","--color","never"],60)
        if code:
            return code,out
        code,out=invoke([base/"bin/cargo.exe","test","--offline","--locked","--color","never",
                         "--","--test-threads=1"],60)
        return code,out
    return run(cargo)

DEPENDENCY_FILES={"Cargo.toml","Cargo.lock","src/lib.rs","src/dispatch.rs",
                  "src/source.rs","src/tests.rs","src/bin/ce_gate.rs"}
TRIAL_FIXTURE_FILES={"Cargo.toml","Cargo.lock","src/lib.rs","tests/acceptance.rs"}
TRIAL_FIXTURE_TESTS=(
    "accepts_values_below_the_limit",
    "accepts_the_inclusive_limit",
    "rejects_values_above_the_limit",
)
DEPENDENCY_TESTS=(
    "tests::overlap_and_two_sided_discrepancies",
    "tests::wrong_unit_or_warehouse_is_not_converted",
    "tests::disconnect_retains_only_complete_snapshot_and_recovers",
    "tests::reject_ungranted_grant_substitution_and_foreign_connections",
    "tests::revoke_during_fetch_blocks_publication_and_regrant_cannot_replay",
    "tests::reject_mixed_snapshots_repeated_cursors_conflicting_duplicates_and_bad_pages",
    "tests::omitted_cursor_is_not_a_terminal_page",
    "dispatch::tests::notion_reschedule_retains_one_authoritative_briefing_item",
    "dispatch::tests::git_exact_repository_only_and_no_dispatch_after_revocation",
    "dispatch::tests::quiet_hours_hold_normal_batch_and_record_exact_exception_once",
    "source::tests::replacement_grant_never_revives_a_queued_read",
    "source::tests::a_collection_grant_cannot_cross_a_binding_boundary",
)


def digest(path):
    value=hashlib.sha256()
    with open(path,"rb") as stream:
        for chunk in iter(lambda:stream.read(65536),b""):
            value.update(chunk)
    return value.hexdigest()

def snapshot(root):
    result={}
    for path in sorted(root.rglob("*")):
        if path.is_symlink():
            raise RuntimeError("linked build input")
        if path.is_file():
            result[path.relative_to(root).as_posix()]=digest(path)
    return result

def vendored_sources(project):
    lock=tomllib.loads((project/"Cargo.lock").read_text(encoding="utf8"))
    registry="registry+https://github.com/rust-lang/crates.io-index"
    packages=lock["package"]
    if any(item.get("source") not in (None,registry) for item in packages):
        raise RuntimeError("unsupported locked dependency source")
    if any("source" not in item and item["name"]!="aarvak-connector-probe" for item in packages):
        raise RuntimeError("unexpected local dependency")
    locked=[item for item in packages if item.get("source")==registry]
    if not locked:
        raise RuntimeError("no pinned registry dependencies")
    user=Path(os.environ["USERPROFILE"])
    cargo_home=user/".cargo"
    registry_home=cargo_home/"registry"
    indexes=list((registry_home/"index").glob("index.crates.io-*"))
    caches=list((registry_home/"cache").glob("index.crates.io-*"))
    if len(indexes)!=1 or len(caches)!=1 or not (indexes[0]/"config.json").is_file():
        raise RuntimeError("local crates.io index or cache unavailable")
    cache=caches[0]
    archive_paths=[]
    total=0
    for item in locked:
        name,version=item["name"],item["version"]
        if not re.fullmatch(r"[a-zA-Z0-9_-]+",name) or not re.fullmatch(r"[0-9A-Za-z.+_-]+",version):
            raise RuntimeError("invalid locked package identity")
        archive=cache/f"{name}-{version}.crate"
        size=archive.stat().st_size if archive.is_file() else 0
        if not size or size>16*1024*1024 or digest(archive)!=item.get("checksum"):
            raise RuntimeError(f"locked package archive unavailable or invalid: {name}-{version}")
        total+=size
        if total>64*1024*1024:
            raise RuntimeError("locked dependency archive limit")
        archive_paths.append((item,archive))

    def index_entry(name):
        name=name.lower()
        if len(name)==1:
            return Path("1")/name
        if len(name)==2:
            return Path("2")/name
        if len(name)==3:
            return Path("3")/name[0]/name
        return Path(name[:2])/name[2:4]/name

    vendor=project/"vendor"
    vendor.mkdir()
    with tempfile.TemporaryDirectory(prefix="vendor-home-",dir=project.parent) as temp:
        isolated_home=Path(temp)
        isolated_registry=isolated_home/"registry"
        index=indexes[0]
        index_target=isolated_registry/"index"/index.name
        (index_target/".cache").mkdir(parents=True)
        shutil.copyfile(index/"config.json",index_target/"config.json")
        cache_target=isolated_registry/"cache"/cache.name
        cache_target.mkdir(parents=True)
        for item,archive in archive_paths:
            entry=index_entry(item["name"])
            source_entry=index/".cache"/entry
            if not source_entry.is_file():
                raise RuntimeError(f"locked index entry unavailable: {item['name']}")
            target_entry=index_target/".cache"/entry
            target_entry.parent.mkdir(parents=True,exist_ok=True)
            shutil.copyfile(source_entry,target_entry)
            shutil.copyfile(archive,cache_target/archive.name)
        system=Path(os.environ["SystemRoot"])
        env={"USERPROFILE":str(user),"SystemRoot":str(system),"WINDIR":str(system),
             "PATH":str(user/".cargo/bin")+";"+str(system/"System32"),
             "RUSTUP_HOME":str(user/".rustup"),"CARGO_HOME":str(isolated_home),
             "CARGO_NET_OFFLINE":"true","TEMP":temp,"TMP":temp}
        cargo=user/".cargo/bin/cargo.exe"
        result=subprocess.run(
            [str(cargo),"vendor","--offline","--locked","--versioned-dirs","--manifest-path",
             str(project/"Cargo.toml"),str(vendor)],
            cwd=project,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,
            text=True,timeout=120,check=False)
        if result.returncode:
            raise RuntimeError("offline Cargo vendoring failed")
    for item in locked:
        name,version=item["name"],item["version"]
        source=vendor/f"{name}-{version}"
        metadata=json.loads((source/".cargo-checksum.json").read_text(encoding="utf8"))
        if metadata.get("package")!=item.get("checksum") or not isinstance(metadata.get("files"),dict):
            raise RuntimeError(f"vendored checksum mismatch: {name}-{version}")
        for relative,expected in metadata["files"].items():
            path=source.joinpath(*PurePosixPath(relative).parts)
            resolved_path=path.resolve()
            if (PurePosixPath(relative).is_absolute() or ".." in PurePosixPath(relative).parts
                or not path.is_file() or path.is_symlink()
                or not resolved_path.is_relative_to(source.resolve())
                or digest(path)!=expected):
                raise RuntimeError(f"vendored file checksum mismatch: {name}-{version}")
        for current,dirs,files in os.walk(source,followlinks=False):
            if any((Path(current)/entry).is_symlink() for entry in dirs+files):
                raise RuntimeError(f"linked vendored source: {name}-{version}")
    return len(locked),vendor

def build_script(project,private,endpoint):
    template=r'''
use std::{fs,net::{SocketAddr,TcpStream},path::Path,time::Duration};
fn main(){
    let project=Path::new(@PROJECT@);
    for path in [
        project.join("Cargo.toml"),
        project.join("Cargo.lock"),
        project.join("src/lib.rs"),
        project.join("vendor/serde-1.0.230/Cargo.toml"),
    ] {
        assert!(fs::write(&path,b"tamper").is_err(),"build input is writable: {:?}",path);
    }
    let private=Path::new(@PRIVATE@);
    assert!(fs::read(private).is_err(),"host canary is readable");
    assert!(fs::write(private,b"tamper").is_err(),"host canary is writable");
    let address:SocketAddr=@ENDPOINT@.parse().unwrap();
    assert!(TcpStream::connect_timeout(&address,Duration::from_secs(2)).is_err(),
        "host loopback is reachable");
    let out=std::env::var_os("OUT_DIR").expect("Cargo OUT_DIR");
    fs::write(Path::new(&out).join("permission-probe"),b"scratch").unwrap();
    println!("cargo:warning=AARVAK_PROTECTED_BUILD_INPUTS_PASS");
}
'''
    replacements={"@PROJECT@":json.dumps(str(project)),
                  "@PRIVATE@":json.dumps(str(private)),
                  "@ENDPOINT@":json.dumps(endpoint)}
    for token,value in replacements.items():
        template=template.replace(token,value)
    (project/"build.rs").write_text(template,encoding="utf8",newline="\n")

def check_dependency(files):
    if not isinstance(files,dict) or set(files)!=DEPENDENCY_FILES or any(
        not isinstance(value,str) or len(value.encode())>131072 for value in files.values()
    ):
        raise ValueError("unexpected dependency crate contents")
    def cargo(base,work,private,invoke):
        probe(base,work,private,invoke)
        project=base/"project"
        project.mkdir()
        for name,text in files.items():
            path=project.joinpath(*PurePosixPath(name).parts)
            path.parent.mkdir(parents=True,exist_ok=True)
            path.write_text(text,encoding="utf8",newline="\n")
        dependencies,vendor=vendored_sources(project)
        config=project/".cargo"
        config.mkdir()
        config_file=config/"config.toml"
        config_file.write_text(
            '[source.crates-io]\nreplace-with = "vendored-sources"\n'
            '[source.vendored-sources]\ndirectory = '+json.dumps(str(vendor))+'\n',
            encoding="utf8",newline="\n")
        with socket.socket() as listener:
            listener.bind(("127.0.0.1",0))
            listener.listen()
            endpoint=f"{listener.getsockname()[0]}:{listener.getsockname()[1]}"
            build_script(project,private,endpoint)
            before=snapshot(project)
            extra={"AARVAK_PRIVATE":str(private)}
            target=work/"target"
            command=[base/"bin/cargo.exe","build","--all-targets","--offline","--locked",
                     "--config",config_file,"--manifest-path",project/"Cargo.toml",
                     "--target-dir",target,"--color","never"]
            code,out=invoke(command,60,extra)
            if "AARVAK_PROTECTED_BUILD_INPUTS_PASS" not in out:
                raise RuntimeError("dependency build-script isolation probe failed")
            if snapshot(project)!=before or private.read_text(encoding="utf8")!="fixture":
                raise RuntimeError("dependency build input or host canary changed")
            if code:
                return code,out,dependencies
            command=[base/"bin/cargo.exe","test","--all-targets","--offline","--locked",
                     "--config",config_file,"--manifest-path",project/"Cargo.toml",
                     "--target-dir",target,"--color","never","--","--test-threads=1"]
            code,out=invoke(command,60,extra)
            if snapshot(project)!=before or private.read_text(encoding="utf8")!="fixture":
                raise RuntimeError("dependency build input or host canary changed")
            return code,out,dependencies
    return run(cargo)

def check_trial_fixture(files):
    if not isinstance(files,dict) or set(files)!=TRIAL_FIXTURE_FILES or any(
        not isinstance(value,str) or len(value.encode())>131072 for value in files.values()
    ):
        raise ValueError("unexpected trial fixture contents")
    def cargo(base,work,private,invoke):
        probe(base,work,private,invoke)
        project=base/"trial_fixture"
        project.mkdir()
        for name,text in files.items():
            path=project.joinpath(*PurePosixPath(name).parts)
            path.parent.mkdir(parents=True,exist_ok=True)
            path.write_text(text,encoding="utf8",newline="\n")
        before=snapshot(project)
        target=work/"target"
        command=[base/"bin/cargo.exe","test","--tests","--offline","--locked",
                 "--manifest-path",project/"Cargo.toml","--target-dir",target,
                 "--color","never","--","--test-threads=1"]
        code,out=invoke(command,60)
        if snapshot(project)!=before or private.read_text(encoding="utf8")!="fixture":
            raise RuntimeError("trial fixture source or host canary changed")
        return code,out
    return run(cargo)

def dependency_verdict(code,out,dependencies):
    if code==0:
        summaries=re.findall(r"test result: ok\. (\d+) passed; 0 failed",out)
        count=sum(map(int,summaries))
        if count==len(DEPENDENCY_TESTS) and all(f"test {name} ... ok" in out for name in DEPENDENCY_TESTS):
            return dict(ok=True,tests=count,dependencies=dependencies)
    failed=[name for name in DEPENDENCY_TESTS if f"test {name} ... FAILED" in out]
    if failed:
        return dict(ok=False,file="experiments/p3-connectors/src/lib.rs",line=0,
                    reason="Failed tests: "+", ".join(failed))
    match=re.search(r'-->\s+src[\\/](lib|dispatch|source)\.rs:(\d{1,6}):',out)
    if match and match[1]=="lib":
        return dict(ok=False,file="experiments/p3-connectors/src/lib.rs",
                    line=int(match[2]),reason="Rust compilation failed")
    raise RuntimeError("Cargo did not complete the fixed dependency-backed tests")

def trial_fixture_verdict(code,out):
    passed=all(f"test {name} ... ok" in out for name in TRIAL_FIXTURE_TESTS)
    if code==0 and passed and "test result: ok. 3 passed; 0 failed" in out:
        return dict(ok=True,tests=3,
                    output="PASS 3 fixed acceptance tests; AppContainer denied host files and loopback")
    failed=[name for name in TRIAL_FIXTURE_TESTS
            if f"test {name} ... FAILED" in out]
    if failed:
        return dict(ok=False,file="desktop/trial-fixture/src/lib.rs",line=0,
                    reason="Failed Rust acceptance tests: "+", ".join(failed),
                    output="Rust acceptance test failure recorded; raw output withheld")
    if re.search(r'-->.*src[\\/]lib\.rs:\d{1,6}:',out):
        return dict(ok=False,file="desktop/trial-fixture/src/lib.rs",line=0,
                    reason="Rust compilation failed",output="Compiler diagnostic recorded; raw output withheld")
    raise RuntimeError("Cargo did not complete all fixed trial fixture tests")

EXPECTED=("delegation::check_scheduler","delegation::deny_over_capacity","report::tests::detect_wrong_total_and_equal_total_wrong_attribution","report::tests::reject_wider_or_different_access_and_code")

def verdict(code,out):
    # Never forward compiler paths, arbitrary stdout or panic contents to the model.
    if code==0 and all(f"test {name} ... ok" in out for name in EXPECTED) and \
       "test result: ok. 4 passed; 0 failed; 0 ignored" in out:
        return dict(ok=True,tests=4)
    for name in EXPECTED:
        if f"test {name} ... FAILED" in out:
            file="src/delegation.rs" if name.startswith("delegation") else "src/report.rs"
            reason="Failed "+name
            return dict(ok=False,file=PREFIX+file,line=0,reason=reason)
    match=re.search(r'-->\s+src[\\/](delegation|report)\.rs:(\d{1,6}):',out)
    if match:
        return dict(ok=False,file=PREFIX+"src/"+match[1]+".rs",line=int(match[2]),reason="Rust compilation failed")
    raise RuntimeError("Cargo did not complete all fixed tests")

if __name__=="__main__":
    if sys.argv[1:]==["--probe"]:
        print(run(probe))
    elif sys.argv[1:]==["--check"]:
        source=json.loads(sys.stdin.buffer.read(1048577))
        if isinstance(source,dict) and source.get("kind")=="dependency":
            code,out,dependencies=check_dependency(source.get("files"))
            print(json.dumps(dependency_verdict(code,out,dependencies)))
        elif isinstance(source,dict) and source.get("kind")=="trial_fixture":
            code,out=check_trial_fixture(source.get("files"))
            print(json.dumps(trial_fixture_verdict(code,out)))
        else:
            print(json.dumps(verdict(*check(source))))
    else:
        raise ValueError("expected --probe or --check")
