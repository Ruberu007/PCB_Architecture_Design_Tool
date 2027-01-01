"""Operator SQLite backup: run against the mounted persistent DB; never overwrites a backup."""
import sqlite3,sys,os
from pathlib import Path
source,target=map(Path,sys.argv[1:3])
if not source.is_file():raise SystemExit('Source database not found')
fd=os.open(target,os.O_CREAT|os.O_EXCL|os.O_WRONLY,0o600);os.close(fd)
try:
 with sqlite3.connect(source.as_uri()+'?mode=ro',uri=True) as src,sqlite3.connect(target) as dst:
  src.backup(dst)
  if dst.execute('pragma integrity_check').fetchone()[0]!='ok':raise RuntimeError('Backup integrity check failed')
 print('Backup created and integrity checked. Encrypt and test an isolated restore before relying on it.')
except BaseException:
 target.unlink(missing_ok=True)
 raise
