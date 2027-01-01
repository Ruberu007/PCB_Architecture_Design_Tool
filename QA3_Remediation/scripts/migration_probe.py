# Reconstruct a populated migration-0014 schema on a disposable current-run copy.
import sqlite3,json,pathlib,hashlib
root=pathlib.Path('/private/tmp/pcb-qa3-migration');root.mkdir(exist_ok=True)
src=sqlite3.connect('file:/private/tmp/pcb-qa3-remediation-final/main.db?mode=ro',uri=True)
dst=sqlite3.connect(root/'upgrade.db');src.backup(dst);src.close()
dst.execute('PRAGMA foreign_keys=OFF')
for table,col in [('power_issue_reviews','context_fingerprint'),('power_calculations','technical_fingerprint'),('functional_issue_reviews','issue_fingerprint')]:dst.execute(f'ALTER TABLE {table} DROP COLUMN {col}')
for table in ['power_issue_review_history','functional_issue_review_history','requirement_extraction_records']:dst.execute(f'DROP TABLE {table}')
dst.execute('DELETE FROM _sqlx_migrations WHERE version=15');dst.commit()
tables=[r[0] for r in dst.execute("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'")]
before={t:{'columns':[r[1] for r in dst.execute(f'PRAGMA table_info("{t}")')],'rows':dst.execute(f'SELECT * FROM "{t}" ORDER BY rowid').fetchall()} for t in tables if t!='_sqlx_migrations'}
pathlib.Path('QA3_Remediation/regression/migration_before.json').write_text(json.dumps(before,default=lambda v:v.hex() if isinstance(v,bytes) else str(v)))
dst.close();print(str(root/'upgrade.db'))
