"""QA2 loopback mock of an OpenAI-compatible /v1/chat/completions endpoint.

Scenario is selected by the configured model name. Output is canned QA data, NOT AI output
and NOT engineering data. Logs record header presence only, never header values.
Usage: python3 -I mock_provider.py <port> <log.jsonl>
"""
import json, sys, time, datetime
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

PORT, LOG = int(sys.argv[1]), sys.argv[2]
DUMMY_KEY = 'qa2-dummy-credential-not-a-secret-7Q2'


def text_req(category, title, excerpt, priority='MANDATORY'):
    return {'content': {'category': category, 'title': title, 'description': title + '. No numeric target was stated.',
                        'requirement_type': 'TEXT', 'target': {'kind': 'TEXT', 'value': title}, 'unit': None,
                        'minimum': None, 'maximum': None, 'tolerance': None, 'priority': priority},
            'origin': 'USER_STATED', 'confidence': 'HIGH', 'rationale': 'Directly stated in the submitted text',
            'source_text': excerpt, 'assumptions': [], 'dependencies': []}


def issue(category, question, reason, excerpt=''):
    return {'category': category, 'source_text': excerpt, 'question': question, 'reason': reason, 'importance': 'HIGH'}


def extraction(prompt):
    def ex(s):  # only use excerpts that exist verbatim; otherwise leave empty
        return s if s in prompt else ''
    reqs = [text_req('BLE', 'Bluetooth Low Energy communication', ex('rechargeable BLE environmental monitoring device')),
            text_req('SENSOR', 'Temperature and humidity sensing', ex('a temperature and humidity sensor')),
            text_req('PROCESSING', 'Low-power microcontroller', ex('a low-power MCU')),
            text_req('BATTERY', 'Single-cell Li-ion rechargeable battery', ex('a single-cell Li-ion battery')),
            text_req('CHARGING', 'USB-C charging', ex('USB-C charging')),
            text_req('RF', 'Suitable BLE antenna implementation', ex('a suitable BLE antenna')),
            text_req('FIRMWARE', 'Programming/debug interface', ex('a programming/debug interface')),
            text_req('POWER', 'Low-power operation', ex('The device must support low-power operation.'))]
    missing = [issue('BATTERY', 'What battery capacity is required?', 'Capacity was not stated; it must not be invented.'),
               issue('POWER', 'What minimum runtime between charges is required?', 'Runtime was not stated.'),
               issue('SENSOR', 'What temperature and humidity accuracy and range are required?', 'Sensor accuracy was not stated.'),
               issue('MECHANICAL', 'What PCB/enclosure dimensions are required?', 'Dimensions were not stated.'),
               issue('RF', 'What BLE range and antenna gain/type are required?', 'Range and antenna gain were not stated.'),
               issue('CHARGING', 'What charging current/time is required?', 'Charging current was not stated.'),
               issue('ENVIRONMENTAL', 'What operating temperature range applies?', 'Environmental limits were not stated.')]
    amb = [issue('POWER', 'What quantitative limit defines low-power operation?', '"Low-power" is not quantified.', ex('The device must support low-power operation.'))]
    return {'requirements': reqs, 'missing_information': missing, 'ambiguities': amb, 'assumptions': [], 'conflicts': [],
            'summary': 'QA2 MOCK: stated functions captured; numeric targets left unknown for engineer review.'}


class H(BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def send(self, status, body, usage=True):
        raw = json.dumps(body).encode()
        self.send_response(status); self.send_header('Content-Type', 'application/json')
        self.send_header('x-request-id', f'qa2-mock-{int(time.time()*1000)}')
        self.send_header('Content-Length', str(len(raw))); self.end_headers(); self.wfile.write(raw)

    def do_POST(self):
        n = int(self.headers.get('Content-Length', 0)); body = json.loads(self.rfile.read(n) or b'{}')
        model = body.get('model', ''); msgs = body.get('messages', []); prompt = msgs[-1]['content'] if msgs else ''
        rf = (body.get('response_format') or {}).get('type')
        entry = {'t': datetime.datetime.now(datetime.timezone.utc).isoformat(), 'path': self.path, 'model': model,
                 'authorization_header_present': 'Authorization' in self.headers, 'response_format': rf,
                 'max_tokens': body.get('max_tokens'), 'prompt_chars': len(prompt),
                 'system_prompt_mentions_never_invent': 'Never invent' in (msgs[0]['content'] if msgs else '')}
        status = 200
        usage = {'prompt_tokens': 123, 'completion_tokens': 45, 'total_tokens': 168}
        content = 'OK'
        if model == 'qa2-mock-quota':
            status, out = 429, {'error': {'message': 'quota', 'type': 'insufficient_quota', 'code': 'insufficient_quota'}}
        elif model == 'qa2-mock-credit':
            status, out = 429, {'error': {'message': 'credit', 'type': 'insufficient_quota', 'code': 'credit_balance_exhausted'}}
        elif model == 'qa2-mock-rate':
            status, out = 429, {'error': {'message': 'slow down', 'type': 'requests', 'code': 'rate_limit_exceeded'}}
        elif model == 'qa2-mock-auth':
            status, out = 401, {'error': {'message': 'bad key', 'type': 'invalid_request_error', 'code': 'invalid_api_key'}}
        elif model == 'qa2-mock-model':
            status, out = 404, {'error': {'message': 'The model does not exist SECRET-UPSTREAM-DETAIL', 'type': 'invalid_request_error', 'code': 'model_not_found'}}
        elif model == 'qa2-mock-500':
            status, out = 500, {'error': {'message': 'internal upstream detail http://internal.example/trace', 'type': 'server_error'}}
        elif model == 'qa2-mock-timeout':
            time.sleep(35); out = None
        else:
            out = None
        if out is None:
            if rf and model == 'qa2-mock-ok':
                content = json.dumps(extraction(prompt))
            elif rf and model == 'qa2-mock-invented':
                x = extraction(prompt)
                x['requirements'].append({'content': {'category': 'BATTERY', 'title': 'Battery capacity 500 mAh', 'description': 'Invented by mock to test guards',
                                          'requirement_type': 'NUMERIC', 'target': {'kind': 'NUMBER', 'value': 500}, 'unit': 'mAh', 'minimum': None, 'maximum': None, 'tolerance': None, 'priority': 'MANDATORY'},
                                          'origin': 'AI_INFERRED', 'confidence': 'LOW', 'rationale': 'QA2 mock invented value', 'source_text': '', 'assumptions': ['Typical wearable size'], 'dependencies': []})
                content = json.dumps(x)
            elif rf and model == 'qa2-mock-fabricated-quote':
                x = extraction(prompt); x['requirements'][0]['source_text'] = 'BLE range must be 100 m'
                content = json.dumps(x)
            elif rf and model == 'qa2-mock-badjson':
                content = 'Here are your requirements: {not json'
            elif rf and model == 'qa2-mock-schema':
                content = json.dumps({'requirements': [{'title': 'missing fields'}]})
            elif model == 'qa2-mock-echo-key':
                content = f'echo {DUMMY_KEY}' if not rf else json.dumps(dict(extraction(prompt), summary=f'leak {DUMMY_KEY}'))
            elif model == 'qa2-mock-nousage':
                usage = None
            out = {'id': 'chatcmpl-qa2', 'object': 'chat.completion', 'model': model + '-upstream-echo',
                   'choices': [{'index': 0, 'message': {'role': 'assistant', 'content': content}, 'finish_reason': 'stop'}]}
            if usage:
                out['usage'] = usage
        entry['mock_http_status'] = status
        with open(LOG, 'a') as f:
            f.write(json.dumps(entry) + '\n')
        try:
            self.send(status, out)
        except BrokenPipeError:
            pass


ThreadingHTTPServer(('127.0.0.1', PORT), H).serve_forever()
