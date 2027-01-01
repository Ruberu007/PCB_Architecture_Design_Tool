"""QA3 loopback mock of an OpenAI-compatible POST /v1/chat/completions endpoint.

Usage: python3 -I mock_provider.py <port> <log.jsonl>
Scenario is selected by the configured model name. Responses are canned QA3 data —
NOT AI output and NOT engineering data. The log records header *presence* only,
never header values, so no credential is ever written to disk. Zero external calls.
"""
import json, sys, time, datetime
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

PORT, LOG = int(sys.argv[1]), sys.argv[2]
DUMMY = 'qa3-dummy-credential-NOT-A-SECRET-9X3'
TEXT = 'Design a rechargeable BLE sensor with temperature and humidity sensing, a single-cell Li-ion battery and USB-C charging.'


def req(cat, title, excerpt):
    return {'content': {'category': cat, 'title': title, 'description': title + '. No numeric target was stated.', 'requirement_type': 'TEXT',
                        'target': {'kind': 'TEXT', 'value': title}, 'unit': None, 'minimum': None, 'maximum': None, 'tolerance': None, 'priority': 'MANDATORY'},
            'origin': 'USER_STATED', 'confidence': 'HIGH', 'rationale': 'Stated in input', 'source_text': excerpt, 'assumptions': [], 'dependencies': []}


def extraction(prompt):
    ex = lambda s: s if s in prompt else ''
    return {'requirements': [req('BLE', 'Bluetooth Low Energy communication', ex('rechargeable BLE sensor')),
                             req('SENSOR', 'Temperature and humidity sensing', ex('temperature and humidity sensing')),
                             req('BATTERY', 'Single-cell Li-ion battery', ex('a single-cell Li-ion battery')),
                             req('CHARGING', 'USB-C charging', ex('USB-C charging'))],
            'missing_information': [{'category': 'BATTERY', 'source_text': '', 'question': 'What battery capacity is required?', 'reason': 'Not stated.', 'importance': 'HIGH'}],
            'ambiguities': [], 'assumptions': [], 'conflicts': [], 'summary': 'QA3 MOCK extraction'}


class H(BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def do_POST(self):
        n = int(self.headers.get('Content-Length', 0)); body = json.loads(self.rfile.read(n) or b'{}')
        model = body.get('model', ''); msgs = body.get('messages', []); prompt = msgs[-1]['content'] if msgs else ''
        rf = (body.get('response_format') or {}).get('type')
        entry = {'t': datetime.datetime.now(datetime.timezone.utc).isoformat(), 'path': self.path, 'model': model,
                 'authorization_header_present': 'Authorization' in self.headers, 'response_format': rf, 'max_tokens': body.get('max_tokens'), 'prompt_chars': len(prompt)}
        status, out, usage = 200, None, {'prompt_tokens': 321, 'completion_tokens': 54, 'total_tokens': 375}
        errors = {'qa3-quota': (429, {'error': {'message': 'quota', 'type': 'insufficient_quota', 'code': 'insufficient_quota'}}),
                  'qa3-rate': (429, {'error': {'message': 'slow down', 'type': 'requests', 'code': 'rate_limit_exceeded'}}),
                  'qa3-auth': (401, {'error': {'message': 'bad key', 'type': 'invalid_request_error', 'code': 'invalid_api_key'}}),
                  'qa3-model': (404, {'error': {'message': 'model missing SECRET-UPSTREAM-DETAIL', 'type': 'invalid_request_error', 'code': 'model_not_found'}}),
                  'qa3-500': (500, {'error': {'message': 'upstream http://internal.example/trace', 'type': 'server_error'}})}
        if model in errors:
            status, out = errors[model]
        elif model == 'qa3-timeout':
            time.sleep(35)
        if out is None:
            if rf and model in ('qa3-ok', 'qa3-ok-b'):
                content = json.dumps(extraction(prompt))
            elif rf and model == 'qa3-badjson':
                content = 'not json {'
            elif model == 'qa3-echo':
                content = json.dumps(dict(extraction(prompt), summary='leak ' + DUMMY)) if rf else 'echo ' + DUMMY
            else:
                content = 'OK'
            out = {'id': 'chatcmpl-qa3', 'object': 'chat.completion', 'model': model + '-upstream-echo',
                   'choices': [{'index': 0, 'message': {'role': 'assistant', 'content': content}, 'finish_reason': 'stop'}]}
            if model != 'qa3-nousage':
                out['usage'] = usage
        entry['mock_http_status'] = status
        with open(LOG, 'a') as f:
            f.write(json.dumps(entry) + '\n')
        raw = json.dumps(out).encode()
        try:
            self.send_response(status); self.send_header('Content-Type', 'application/json'); self.send_header('Content-Length', str(len(raw))); self.end_headers(); self.wfile.write(raw)
        except BrokenPipeError:
            pass


ThreadingHTTPServer(('127.0.0.1', PORT), H).serve_forever()
