#!/bin/sh
# QA3 migration 0014 validation on DISPOSABLE databases only.
# Usage: migration_0014.sh <scratch_dir> <old_server_bin> <new_server_bin> <prod_db_path> <out_dir>
# 1) Pre-remediation binary (commit 529d70c, migrations <= 0013) creates legacy data incl. a
#    requirement analysis through the loopback mock provider.
# 2) Current binary upgrades the same file (applies 0014); row counts are compared.
# 3) Identical re-analysis must reuse the legacy analysis (legacy fallback path).
# 4) Restart persistence. 5) A COPY of the production DB (never the original) is upgraded.
set -u
S=$1; OLD=$2; NEW=$3; PROD=$4; OUT=$5
M=$S/mig; mkdir -p $M; rm -f $M/legacy.db* $M/prod_copy.db*
H='-H X-PCB-Client:desktop-v1 -H Content-Type:application/json'
TEXT='Design a rechargeable BLE sensor with temperature and humidity sensing, a single-cell Li-ion battery and USB-C charging.'
counts() { for t in projects engineering_requirements requirement_analyses requirement_issues requirement_analysis_fingerprints _sqlx_migrations; do printf '%s=%s ' $t "$(sqlite3 $1 "select count(*) from $t" 2>/dev/null || echo ABSENT)"; done; echo; }
start() { stop; (cd $M && env -u PCB_CONFIG -u PCB_AI_API_KEY PCB_DATABASE_URL="sqlite://$2?mode=rwc" PCB_PORT=3032 $1 >> $M/server_$3.log 2>&1 & echo $! > $M/pid); sleep 3; }
stop() { for x in $(lsof -tnP -iTCP:3032 -sTCP:LISTEN); do kill $x; done; sleep 2; }
api() { curl -s -X $1 $H http://127.0.0.1:3032$2 ${3:+-d "$3"}; }
cfg='{"config":{"provider":"OPENAI_COMPATIBLE","base_url":"http://127.0.0.1:18093/v1","model":"qa3-ok","structured_output":"JSON_SCHEMA"},"api_key":"qa3-dummy-credential-NOT-A-SECRET-9X3"}'
{
echo "== phase 1: legacy (529d70c) binary"
start $OLD $M/legacy.db old
P=$(api POST /api/projects "{\"name\":\"QA3 legacy migration project\",\"description\":\"disposable\",\"natural_language_requirements\":\"$TEXT\"}" | python3 -c 'import json,sys;print(json.load(sys.stdin)["id"])')
echo "project=$P"
api POST /api/projects/$P/requirements '{"content":{"category":"BLE","title":"Engineer requirement","description":"QA3 legacy row","requirement_type":"TEXT","target":{"kind":"TEXT","value":"x"},"unit":null,"tolerance":null,"minimum":null,"maximum":null,"priority":"MANDATORY"}}' > /dev/null
api PUT /api/ai/config "$cfg" > /dev/null
api POST /api/projects/$P/requirements/analyze "{\"text\":\"$TEXT\"}" | python3 -c 'import json,sys;d=json.load(sys.stdin);print("legacy analyze drafts:",len(d.get("requirements",[])))'
stop
echo "legacy migrations: $(sqlite3 $M/legacy.db 'select group_concat(version) from _sqlx_migrations')"
echo "BEFORE: $(counts $M/legacy.db)"
sqlite3 $M/legacy.db "select id,review_status,content_revision from engineering_requirements order by sequence" > $M/req_before.txt
echo "== phase 2: current binary upgrade"
start $NEW $M/legacy.db new
echo "after-upgrade migrations: $(sqlite3 $M/legacy.db 'select group_concat(version) from _sqlx_migrations')"
echo "AFTER_UPGRADE: $(counts $M/legacy.db)"
sqlite3 $M/legacy.db "select id,review_status,content_revision from engineering_requirements order by sequence" > $M/req_after.txt
cmp -s $M/req_before.txt $M/req_after.txt && echo "requirement rows identical: YES" || echo "requirement rows identical: NO"
echo "fingerprint index: $(sqlite3 $M/legacy.db "select name from sqlite_master where name='requirement_analysis_fingerprint_lookup'")"
api PUT /api/ai/config "$cfg" > /dev/null
api POST /api/projects/$P/requirements/analyze "{\"text\":\"$TEXT\"}" | python3 -c 'import json,sys;d=json.load(sys.stdin);print("post-upgrade identical analyze drafts:",len(d.get("requirements",[])))'
echo "AFTER_REANALYZE: $(counts $M/legacy.db)"
echo "fingerprint rows: $(sqlite3 $M/legacy.db 'select analysis_id||":"||substr(fingerprint,1,12) from requirement_analysis_fingerprints')"
stop
echo "== phase 3: restart persistence"
start $NEW $M/legacy.db restart
echo "AFTER_RESTART: $(counts $M/legacy.db)"
api GET /api/projects/$P/requirements | python3 -c 'import json,sys;d=json.load(sys.stdin);print("restart workspace drafts:",len(d.get("requirements",[])),"analyses:",len(d.get("analyses",[])))'
stop
echo "== phase 4: COPY of production DB (original untouched)"
cp "$PROD" $M/prod_copy.db
echo "prod copy before: migrations=$(sqlite3 $M/prod_copy.db 'select group_concat(version) from _sqlx_migrations') $(counts $M/prod_copy.db)"
start $NEW $M/prod_copy.db prod
api GET /api/projects | python3 -c 'import json,sys;print("projects via API:",len(json.load(sys.stdin)))'
stop
echo "prod copy after: migrations=$(sqlite3 $M/prod_copy.db 'select group_concat(version) from _sqlx_migrations') $(counts $M/prod_copy.db)"
echo "integrity_check: $(sqlite3 $M/prod_copy.db 'pragma integrity_check') / $(sqlite3 $M/legacy.db 'pragma integrity_check')"
echo "foreign_key_check rows: $(sqlite3 $M/legacy.db 'pragma foreign_key_check' | wc -l | tr -d ' ')"
} 2>&1 | tee $OUT/migration_0014_run.log
