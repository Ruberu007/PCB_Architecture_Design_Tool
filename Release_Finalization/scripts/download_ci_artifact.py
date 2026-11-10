"""Resume large private CI artifact downloads; verify GitHub's archive digest."""
import hashlib
import json
from pathlib import Path
import subprocess
import time
import urllib.error
import urllib.request
import zipfile


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *args):
        return None


def download(gh, repo, run, name, destination):
    metadata=json.loads(subprocess.check_output([gh,'api',f'repos/{repo}/actions/runs/{run}/artifacts'],text=True))
    artifact=next(a for a in metadata['artifacts'] if a['name']==name)
    cache=Path('/private/tmp/pcb-native-artifact-cache');cache.mkdir(mode=0o700,exist_ok=True)
    archive=cache/f"{artifact['id']}.zip"
    expected=artifact.get('digest','').removeprefix('sha256:')
    complete=bool(expected and archive.exists() and hashlib.sha256(archive.read_bytes()).hexdigest()==expected)
    for attempt in range(12):
        if complete:break
        token=subprocess.check_output([gh,'auth','token','--hostname','github.com'],text=True).strip()
        request=urllib.request.Request(f"https://api.github.com/repos/{repo}/actions/artifacts/{artifact['id']}/zip",headers={'Authorization':'Bearer '+token,'Accept':'application/vnd.github+json'})
        try:
            urllib.request.build_opener(NoRedirect()).open(request,timeout=60)
            raise RuntimeError('Expected a signed artifact redirect')
        except urllib.error.HTTPError as response:
            if response.code!=302:raise RuntimeError(f'Artifact authorization returned HTTP {response.code}') from None
            url=response.headers['Location']
        del token,request
        offset=archive.stat().st_size if archive.exists() else 0
        headers={'Accept-Encoding':'identity'}
        if offset:headers['Range']=f'bytes={offset}-'
        try:
            with urllib.request.urlopen(urllib.request.Request(url,headers=headers),timeout=60) as response:
                mode='ab' if response.status==206 and offset else 'wb'
                with archive.open(mode) as output:
                    while chunk:=response.read(1024*1024):output.write(chunk)
            complete=True
        except (OSError,urllib.error.URLError):
            print(f'Artifact transfer retry {attempt+1}; preserved {archive.stat().st_size if archive.exists() else 0} bytes',flush=True)
            time.sleep(2)
    assert complete,'Artifact download did not complete'
    actual=hashlib.sha256(archive.read_bytes()).hexdigest()
    assert expected and actual==expected,'GitHub artifact archive digest mismatch'
    with zipfile.ZipFile(archive) as zipped:
        assert zipped.testzip() is None
        for member in zipped.infolist():
            path=Path(member.filename.replace('\\','/'))
            assert not path.is_absolute() and '..' not in path.parts
            assert (member.external_attr>>16)&0o170000 != 0o120000,'Unexpected archive symlink'
        zipped.extractall(destination)
    return {'artifact_id':artifact['id'],'archive_sha256':actual,'name':name}
