 
from pathlib import Path
import hashlib
import json
import os
import shutil
import subprocess
import tempfile
import ctypes
from ctypes import wintypes

repo = Path(__file__).resolve().parents[2]
ps = ['powershell.exe', '-NoLogo', '-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-File']

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def snapshot(folder):
    return {p.relative_to(folder).as_posix(): p.read_bytes() for p in folder.rglob('*') if p.is_file()}

def read(path):
    return json.loads(path.read_text(encoding='utf-8-sig'))

with tempfile.TemporaryDirectory(prefix='ValProject portable test ') as folder:
    base = Path(folder)
    bundle = base / 'Archive téléchargée'
    candidate = bundle / 'ValProject'
    destination = base / 'Autre disque/Jeux/Mes lanceurs/ValProject'
    appdata = base / 'Autre compte Windows/LocalAppData'
    state = appdata / 'ValProject'
    (candidate / 'runtime/bin').mkdir(parents=True)
    state.mkdir(parents=True)
    (candidate / 'ValProject.exe').write_bytes(b'new release executable fixture')
    (candidate / 'logo.ico').write_bytes(b'icon fixture')
    (candidate / 'runtime/bin/ValProject.Engine.exe').write_bytes(b'engine fixture')
    (candidate / 'runtime/state-root.txt').write_text(r'C:\Users\Auteur\AppData\Local\ValProject', encoding='utf-8')
    manifest = {'product': 'ValProject', 'version': '2.10.1', 'files': {
        p.relative_to(candidate).as_posix(): sha(p) for p in candidate.rglob('*') if p.is_file()}}
    (candidate / 'manifest.json').write_text(json.dumps(manifest), encoding='utf-8')
    script = bundle / 'Installer-version-validee.ps1'
    shutil.copy2(repo / 'tools/deployer-version-validee.ps1', script)
    original = snapshot(candidate)
    env = {**os.environ, 'LOCALAPPDATA': str(appdata)}

    def run(*arguments, success=True):
        result = subprocess.run(ps + [str(script), '-SansIntegrationWindows', '-NonInteractif',
                                     *map(str, arguments)], capture_output=True, text=True,
                                encoding='utf-8-sig', env=env, timeout=60)
        assert result.returncode == (0 if success else 1), (result.stdout, result.stderr)
        assert not result.stderr, result.stderr
        return result.stdout.strip()

    def plan(*arguments):
        return json.loads(run('-Plan', *arguments))

    run('-Verifier', '-Destination', destination)
    assert not destination.exists() and not (state / 'version-installee.json').exists()
    assert snapshot(candidate) == original
    print('PASS: read-only verification accepts a package from a different Windows account.', flush=True)

    destination.parent.mkdir(parents=True)
    shutil.copytree(candidate, destination)
    installed_manifest = read(destination / 'manifest.json')
    installed_manifest['version'] = '2.9.0'
    (destination / 'manifest.json').write_text(json.dumps(installed_manifest), encoding='utf-8')
    (destination / 'old-leftover.txt').write_bytes(b'old product file')
    (state / 'version-installee.json').write_text(json.dumps({'path': str(destination)}), encoding='utf-8')
    save = state / 'save-slots/story/slot-1/save.dat'
    save.parent.mkdir(parents=True)
    save.write_bytes(b'personal story save - never move')
    settings = state / 'ValProject.ini'
    settings.write_text('GameDir=E:\\Jeux\\GTA6\n', encoding='utf-8')
    assert plan()['destination'] == str(destination)
    run()
    record = read(state / 'version-installee.json')
    archive = Path(record['archive'])
    assert archive.parent == destination.parent and (archive / 'old-leftover.txt').is_file()
    assert not (destination / 'old-leftover.txt').exists()
    assert (destination / 'runtime/state-root.txt').read_text(encoding='utf-8-sig').strip() == str(state)
    assert read(destination / 'manifest.json')['files']['runtime/state-root.txt'].lower() == sha(destination / 'runtime/state-root.txt')
    assert record['sourceManifestHash'].lower() == sha(candidate / 'manifest.json')
    assert record['manifestHash'].lower() == sha(destination / 'manifest.json')
    assert record['version'] == '2.10.1'
    assert snapshot(candidate) == original
    assert not list(destination.parent.glob('.ValProject-stage-*'))
    print('PASS: automatic update uses the recorded custom location and current profile; backup stays on the installation volume.', flush=True)

    search = base / 'Emplacement déplacé'
    search.mkdir()
    moved = search / 'Mon application'
    destination.rename(moved)
    assert plan('-RacinesRecherche', search)['destination'] == str(moved)
    twin = search / 'Deuxième installation'
    shutil.copytree(moved, twin)
    ambiguous = plan('-RacinesRecherche', search)
    assert ambiguous['needsSelection'] and not ambiguous['destination'] and len(ambiguous['choices']) == 2
    before_moved, before_twin = snapshot(moved), snapshot(twin)
    assert '-Destination' in run('-RacinesRecherche', search, success=False)
    assert snapshot(moved) == before_moved and snapshot(twin) == before_twin
    print('PASS: relocated installation is discovered; ambiguous installations require a choice and remain unchanged.', flush=True)

    run('-Destination', moved)
    assert read(state / 'version-installee.json')['path'] == str(moved)
    local = read(moved / 'manifest.json')
    local['version'] = '9.0.0'
    (moved / 'manifest.json').write_text(json.dumps(local), encoding='utf-8')
    before = snapshot(moved)
    assert 'ancienne version' in run('-Destination', moved, success=False)
    assert snapshot(moved) == before
    local['version'] = '2.10.1'
    (moved / 'manifest.json').write_text(json.dumps(local), encoding='utf-8')
    print('PASS: explicit selection and repair work; version downgrade is refused.', flush=True)

    foreign = base / 'Documents personnels'
    foreign.mkdir()
    (foreign / 'keep.txt').write_bytes(b'not a product')
    game = base / 'Dossier jeu'
    shutil.copytree(candidate, game)
    (game / 'MicrosoftGame.Config').write_bytes(b'game must not move')
    before = snapshot(moved)
    assert 'reconnue' in run('-Destination', foreign, success=False)
    assert 'contient le jeu' in run('-Destination', game, success=False)
    assert 'indépendants' in run('-Destination', candidate, success=False)
    assert 'racine' in run('-Destination', base.anchor, success=False)
    (candidate / 'logo.ico').write_bytes(b'corrupted candidate')
    assert 'logo.ico' in run('-Destination', moved, success=False)
    (candidate / 'logo.ico').write_bytes(original['logo.ico'])
    assert snapshot(moved) == before and (foreign / 'keep.txt').read_bytes() == b'not a product'
    print('PASS: foreign/game/root/source destinations and corrupt packages are refused without changing the product.', flush=True)

     
    kernel = ctypes.WinDLL('kernel32', use_last_error=True)
    kernel.CreateFileW.argtypes = [wintypes.LPCWSTR, wintypes.DWORD, wintypes.DWORD,
                                  wintypes.LPVOID, wintypes.DWORD, wintypes.DWORD, wintypes.HANDLE]
    kernel.CreateFileW.restype = wintypes.HANDLE
    kernel.CloseHandle.argtypes = [wintypes.HANDLE]
    handle = kernel.CreateFileW(str(moved), 0x80000000, 3, None, 3, 0x02000000, None)
    assert handle != wintypes.HANDLE(-1).value, ctypes.get_last_error()
    try:
        before = snapshot(moved)
        run('-Destination', moved, success=False)
        assert snapshot(moved) == before
        assert not list(moved.parent.glob('.ValProject-stage-*'))
        assert not list(state.glob('installation-*.tmp'))
    finally:
        kernel.CloseHandle(handle)
    print('PASS: a Windows directory lock leaves the old installation intact and removes temporary staging files.', flush=True)

     
    engine = moved / 'runtime/bin/ValProject.Engine.exe'
    engine_bytes = engine.read_bytes()
    source = base / 'Engine.cs'
    source.write_text('class Engine { static void Main() { System.Threading.Thread.Sleep(120000); } }', encoding='utf-8')
    compiler = Path(os.environ['WINDIR']) / 'Microsoft.NET/Framework64/v4.0.30319/csc.exe'
    subprocess.run([str(compiler), '/nologo', '/target:exe', '/out:' + str(engine), str(source)],
                   check=True, capture_output=True)
    process = subprocess.Popen([str(engine)], creationflags=subprocess.CREATE_NO_WINDOW)
    try:
        before = snapshot(moved)
        assert 'Fermez le jeu' in run('-Destination', moved, success=False)
        assert process.poll() is None and snapshot(moved) == before
    finally:
         
        if process.poll() is None:
            process.terminate()
        process.wait(timeout=10)
        engine.write_bytes(engine_bytes)
    assert save.read_bytes() == b'personal story save - never move'
    assert settings.read_text(encoding='utf-8') == 'GameDir=E:\\Jeux\\GTA6\n'
    assert snapshot(candidate) == original
    assert not list(state.glob('installation-*.tmp'))
    print('PASS: active game is never stopped or moved; settings, personal saves and original package are preserved.', flush=True)

     
     
    mask = kernel.GetLogicalDrives()
    letter = next(c for c in 'ZYXWVUTSRQPONMLKJIHGFED' if not mask & (1 << (ord(c) - ord('A')))) + ':'
    backing = base / 'Lecteur de test'
    backing.mkdir()
    subprocess.run(['subst.exe', letter, str(backing)], check=True, capture_output=True)
    try:
        other = Path(letter + '/Lanceurs/ValProject')
        other.parent.mkdir()
        shutil.copytree(candidate, other)
        local = read(other / 'manifest.json')
        local['version'] = '2.9.0'
        (other / 'manifest.json').write_text(json.dumps(local), encoding='utf-8')
        run('-Destination', other)
        record = read(state / 'version-installee.json')
        assert Path(record['path']) == other
        assert Path(record['archive']).parent == other.parent
        assert (other / 'runtime/state-root.txt').read_text(encoding='utf-8-sig').strip() == str(state)
    finally:
        subprocess.run(['subst.exe', letter, '/D'], check=True, capture_output=True)
    print('PASS: update succeeds on another drive letter (private SUBST mapping), with user data on the original drive.', flush=True)
    print('PASS: portable production updater integration suite completed.', flush=True)
