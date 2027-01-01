"""Collect successful native CI installers with manifest verification; no publication."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
from download_ci_artifact import download

ROOT = Path(__file__).resolve().parents[2]
REPO = 'Ruberu007/PCB_Architecture_Design_Tool'


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--run', required=True, type=int)
    parser.add_argument('--gh', default='gh')
    parser.add_argument('--destination', default='PCB_Architect_AI_Release')
    args = parser.parse_args()
    gh = args.gh
    def query(*command):
        return json.loads(subprocess.check_output([gh, *command], text=True))
    run = query('run', 'view', str(args.run), '--repo', REPO, '--json', 'conclusion,status,headSha,jobs,url')
    assert run['status'] == 'completed' and run['conclusion'] == 'success', 'Only collect a successful completed native workflow'
    stage = Path(tempfile.mkdtemp(prefix='pcb-native-download-'))
    copied = []
    origins = []
    release = (ROOT / args.destination).resolve()
    assert release.is_relative_to(ROOT), 'Destination must remain inside this workspace'
    for platform, evidence_name, extensions in [('Windows', 'windows', {'.exe', '.msi'}), ('Linux', 'linux', {'.AppImage', '.deb', '.rpm'})]:
        folder = stage / platform
        receipt = download(gh, REPO, args.run, f'PCB-Architect-AI-{platform}-x64-{args.run}', folder)
        origin = json.loads((folder / 'Build_Provenance.json').read_text()) if (folder / 'Build_Provenance.json').exists() else {'source_commit': run['headSha'], 'build_run': args.run}
        origins.append(origin)
        manifest = json.loads((folder / 'Artifact_Manifest.json').read_text())
        for item in manifest['files']:
            relative = Path(item['path'].replace('\\', '/'))
            assert not relative.is_absolute() and '..' not in relative.parts
            file = folder / relative
            assert hashlib.sha256(file.read_bytes()).hexdigest() == item['sha256'], relative
        evidence = stage / f'{platform}-evidence'
        download(gh, REPO, args.run, f'native-validation-{platform}-x64-{args.run}', evidence)
        smoke = json.loads((evidence / f'{evidence_name}-smoke.json').read_text())
        assert smoke['status'] == 'PASS', smoke
        target = release / 'Validation' / f'native-{platform}'
        target.mkdir(parents=True, exist_ok=True)
        shutil.copy2(evidence / f'{evidence_name}-smoke.json', target)
        shutil.copy2(folder / 'Artifact_Manifest.json', target)
        (target/'Download_Receipt.json').write_text(json.dumps(receipt,indent=2))
        for extension in extensions:
            found = list(folder.rglob('*' + extension))
            assert len(found) == 1, (extension, found)
            source = found[0]
            destination = release / platform / ({'.exe': 'installers', '.msi': 'installers', '.AppImage': 'AppImage', '.deb': 'Debian', '.rpm': 'RPM'}[extension]) / source.name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(source, destination)
            if extension == '.AppImage':
                destination.chmod(0o755)
            copied.append({'path': str(destination.relative_to(release)), 'sha256': hashlib.sha256(destination.read_bytes()).hexdigest(), 'bytes': destination.stat().st_size, 'run': args.run, 'source_commit': origin['source_commit']})
    assert len({(str(x['build_run']), x['source_commit']) for x in origins}) == 1, 'Platform packages came from different builds'
    provenance = {'build_run': origin['build_run'], 'acceptance_commit': run['headSha'], 'run': args.run, 'url': run['url'], 'source_commit': origin['source_commit'], 'status': 'BUILT_WITH_INSTALLED_NSIS_AND_DEB_LIFECYCLE_SMOKE_PASS', 'limits': ['Unsigned candidates', 'MSI/AppImage/RPM runtime acceptance not performed', 'Existing security review gates still apply'], 'artifacts': copied}
    (release / 'Validation' / 'native-build-provenance.json').write_text(json.dumps(provenance, indent=2))
    print(json.dumps(provenance, indent=2))


if __name__ == '__main__':
    main()
