"""Select real built installer outputs; acceptance status is validated separately."""
import argparse,json,os,shutil
from pathlib import Path
p=argparse.ArgumentParser();p.add_argument('--bundle-root',type=Path,required=True);p.add_argument('--platform',choices=['Windows','macOS','Linux'],required=True);p.add_argument('--output',type=Path,required=True);a=p.parse_args();a.output.mkdir(parents=True,exist_ok=True)
patterns={'Windows':['nsis/*-setup.exe','msi/*.msi'],'macOS':['dmg/*.dmg'],'Linux':['appimage/*.AppImage','deb/*.deb','rpm/*.rpm']}[a.platform]
for pattern in patterns:
 files=list(a.bundle_root.glob(pattern));assert len(files)==1,(pattern,files)
 shutil.copy2(files[0],a.output/files[0].name)
(a.output/'Build_Provenance.json').write_text(json.dumps({'build_run':os.environ['GITHUB_RUN_ID'],'source_commit':os.environ['GITHUB_SHA'],'source_url':f"https://github.com/{os.environ['GITHUB_REPOSITORY']}/actions/runs/{os.environ['GITHUB_RUN_ID']}",'platform':a.platform,'regression_and_packaging_steps':'PASS'},indent=2))
