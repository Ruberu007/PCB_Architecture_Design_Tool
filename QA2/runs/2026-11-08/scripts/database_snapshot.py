from pathlib import Path
import sqlite3,json,hashlib,sys
Q=Path(__file__).resolve().parents[1];S=Path(json.load(open(Q/'environment/runtime.json'))['scratch']);db=S/'qa2.db'
c=sqlite3.connect(db.as_uri()+'?mode=ro',uri=True);result={}
for (name,) in c.execute("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name"):
 rows=c.execute('SELECT * FROM "'+name.replace('"','""')+'"').fetchall()
 values=sorted(json.dumps(row,default=lambda b:{'binary_sha256':hashlib.sha256(b).hexdigest()},sort_keys=True) for row in rows)
 result[name]={'rows':len(rows),'sha256':hashlib.sha256('\n'.join(values).encode()).hexdigest()}
result={'scope':'Isolated QA2 database only; read-only SQLite snapshot','tables':result,'sqlite_integrity':c.execute('PRAGMA integrity_check').fetchone()[0],'foreign_key_violations':c.execute('PRAGMA foreign_key_check').fetchall()};c.close();(Q/('environment/database_'+sys.argv[1]+'.json')).write_text(json.dumps(result,indent=2)+'\n');print(sys.argv[1],len(result['tables']),result['sqlite_integrity'])
