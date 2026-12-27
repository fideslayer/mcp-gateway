"""Real Gateway -> Registry -> Auth Service regression gate.

Run check-signed-rest.sh by hand; it runs this gate after checking out the repositories. No live credentials or application data are read/mutated.

Prerequisites:
  Rust/Cargo plus repository-native nextest and linecheck; Docker; Python 3.11+.
  python3.12 -m venv .venv-signed-rest
  .venv-signed-rest/bin/pip install -r scripts/signed-rest-requirements.txt
  git submodule update --init
  Auth Service checkout with /v1/service/workspace-actions/check (merged revision
  d68bd68358537724237b669eb087fff83c64ff20 or a successor).

Run the complete gate from the Gateway checkout:
  AUTH_SERVICE_SOURCE=/absolute/path/auth-service \\
  SIGNED_REST_PYTHON="$PWD/.venv-signed-rest/bin/python" \\
  sh scripts/check-signed-rest.sh

REGISTRY_SOURCE optionally selects a candidate Registry checkout; default is the
contract submodule. FLOW_BUDGET_CHROMIUM and FLOW_BUDGET_FONT_DIR select the Flow
layout renderer; the shell gate defaults them (Playwright cache, submodule fonts).
The gate builds all three binaries. PostgreSQL 17 is started
with a loopback published port and removed afterward. To reuse a disposable
container, set SIGNED_REST_POSTGRES_CONTAINER: its name must include 'test', and
POSTGRES_USER/PASSWORD/DB and a published port must be configured. Only generated
random databases are dropped in reused containers. Missing prerequisites fail
closed, never bypass the hook. CARGO_TARGET_DIR optionally shares build artifacts.

This module's direct CLI accepts prebuilt binaries for before/after comparison.
--expect-red requires generated export failure AND actual signed REST HTTP 401;
normal delivery never runs red mode. Temporary RSA JWT/JWKS and random isolated
PostgreSQL databases exercise actual services, not fixture authorization replies.
A transparent loopback observer forwards real Registry responses and asserts no
Authorization header crosses the Gateway -> Registry boundary.

Coverage: Auth canonical subject/membership, unchanged direct bearer export,
generated export/system creation, Flow instructions round-trip and import-plan;
missing/wrong key, missing/tampered/expired signature, tampered channel/credential/client,
malformed Authorization
no-downgrade, workspace mismatch, nonmember and wrong Auth service key. Rejected
writes must leave export unchanged. Owner/member/archived policy and additional
signature edges are protected in owning service unit suites. No finite suite
proves regressions impossible. Processes and generated databases are cleaned up.

Canonical bundle version is the string '2.0.0'; Flow definitions use instructions,
not legacy skill. Numeric version 2 is not silently converted: migrate a copy
explicitly before planning. Existing user bundles are never rewritten/imported.
Import-plan is non-mutating. Generated typed Registry contracts own the schema.
"""
import argparse
import asyncio
import base64
import hashlib
import hmac
import json
import os
from pathlib import Path
import socket
import subprocess
import sys
import tempfile
import time
import urllib.request
import urllib.error
import uuid
from urllib.parse import quote

from cryptography.hazmat.primitives.asymmetric import rsa, padding
from cryptography.hazmat.primitives import hashes
import httpx
from signed_rest_observer import RegistryObserver
from mcp import ClientSession
from mcp.client.streamable_http import streamable_http_client


def b64(data):
    return base64.urlsafe_b64encode(data).decode().rstrip('=')


def port():
    with socket.socket() as sock:
        sock.bind(('127.0.0.1', 0))
        return sock.getsockname()[1]


def request(url, method='GET', body=None, headers=None):
    req = urllib.request.Request(url, data=None if body is None else json.dumps(body).encode(),
                                 headers={'content-type': 'application/json', **(headers or {})}, method=method)
    try:
        with urllib.request.urlopen(req, timeout=15) as response:
            return response.status, json.load(response)
    except urllib.error.HTTPError as error:
        return error.code, error.read().decode()


def checked(label, actual, expected):
    assert actual == expected, f'{label}: expected {expected}, got {actual}'
    print(f'PASS {label}: {actual}', flush=True)


def signed(subject, workspace, age=0):
    # Mirrors the Gateway's v2 context assertion (create_signed_service_identity_headers.rs).
    stamp, nonce = str(int(time.time()) - age), uuid.uuid4().hex
    return signed_v2_headers(b'e2e-context-secret', subject, workspace, stamp, nonce)


def signed_v2_headers(secret, subject, workspace, stamp, nonce, name=None, client_name=None):
    payload = f'v2\n{subject}\n{workspace}\n{stamp}\n{nonce}\nmcp\nmcp_oauth\n-'
    names = {}
    if name is not None or client_name is not None:
        encoded = [quote(name or '', safe='-._~'), quote(client_name or '', safe='-._~')]
        payload += '\n' + '\n'.join(encoded)
        names = {'x-fideslayer-context-name': encoded[0], 'x-fideslayer-context-client-name': encoded[1]}
    signature = hmac.new(secret, payload.encode(), hashlib.sha256).hexdigest()
    fields = [('version', 'v2'), ('sub', subject), ('workspace-id', workspace), ('issued-at', stamp), ('nonce', nonce),
              ('channel', 'mcp'), ('credential-type', 'mcp_oauth'), ('client', '-'), ('signature', signature)]
    return {'x-mcp-api-key': 'e2e-gateway-key', **{'x-fideslayer-context-' + k: v for k, v in fields}, **names}


def named(subject, workspace, name):
    # A context whose signature covers the verified name, as the Gateway signs it for a named token.
    stamp, nonce = str(int(time.time())), uuid.uuid4().hex
    return signed_v2_headers(b'e2e-context-secret', subject, workspace, stamp, nonce, name=name, client_name='Third-party MCP client')


async def exercise(auth_url, registry_url, gateway_url, token, red):
    bearer = {'authorization': 'Bearer ' + token, 'x-auth-service-key': 'e2e-service-key'}
    status, workspace = request(auth_url + '/v1/workspaces', 'POST', {'name': 'Disposable signed REST test'}, bearer)
    checked('real Auth Service workspace setup', status, 200)
    wid = workspace['id']
    status, verified = request(auth_url + '/v1/verify', 'POST', {}, bearer)
    checked('Auth verified canonical subject', verified['user_id'], 'auth0|signed-rest-e2e')
    checked('Auth verified workspace', wid in verified['workspace_ids'], True)
    export_url = registry_url + '/api/v1/workspaces/' + wid + '/export'
    checked('unchanged direct bearer export', request(export_url, headers=bearer)[0], 200)
    async with httpx.AsyncClient(headers={'Authorization': 'Bearer ' + token}) as client:
        async with streamable_http_client(gateway_url + '/mcp', http_client=client) as (read, write):
            async with ClientSession(read, write) as session:
                await session.discover()  # the Gateway is stateless 2026-07-28; initialize() sends a pre-2026 handshake
                result = await session.call_tool('registry__export_workspace', {'path': {'workspace_id': wid}, 'workspace_id': wid})
                if red:
                    checked('baseline generated REST export fails', result.is_error, True)
                    checked('baseline signed REST HTTP status', request(export_url, headers=signed('auth0|signed-rest-e2e', wid))[0], 401)
                    print('RED confirmed: actual authenticated Gateway generated REST export returns Registry 401')
                    return
                assert not result.is_error, str(result)
                print('PASS actual generated Gateway REST export', flush=True)
                checked('Registry accepts a named signed context', request(export_url, headers=named('auth0|signed-rest-e2e', wid, 'Dana K.'))[0], 200)
                renamed = named('auth0|signed-rest-e2e', wid, 'Dana K.')
                renamed['x-fideslayer-context-name'] = 'Mallory'
                checked('Registry refuses a changed name', request(export_url, headers=renamed)[0] in (401, 403), True)
                exported = json.loads(result.content[0].text)
                if 'body' in exported: exported = exported['body']
                checked('canonical export version', exported['version'], '2.0.0')
                result = await session.call_tool('registry__create_system', {'workspace_id': wid, 'body': {'workspace_id': wid, 'name': 'E2E system'}})
                assert not result.is_error, str(result)
                print('PASS generated REST write', flush=True)
                created = json.loads(result.content[0].text)
                if 'body' in created: created = created['body']
                status, _ = request(registry_url + '/api/v1/flows', 'POST', {
                    'name': 'signed-rest-sentinel', 'instructions': 'Verify the disposable test state.',
                    'system_id': created['id']}, bearer)
                checked('disposable flow setup', status, 200)
                result = await session.call_tool('registry__export_workspace', {'path': {'workspace_id': wid}, 'workspace_id': wid})
                assert not result.is_error, str(result)
                exported = json.loads(result.content[0].text)
                if 'body' in exported: exported = exported['body']
                checked('export preserves instructions', exported['systems'][0]['flows'][0]['instructions'], 'Verify the disposable test state.')
                async with httpx.AsyncClient() as direct:
                    upstream = await direct.get(export_url, headers=bearer)
                    upstream.raise_for_status()
                checked('MCP text preserves exact Registry export bytes', result.content[0].text == upstream.text, True)
                checked('Export root property order', list(exported), ['version', 'systems'])
                checked('System property priority', list(exported['systems'][0]), ['name', 'environments', 'flows'])
                repeated = await session.call_tool('registry__export_workspace', {'path': {'workspace_id': wid}, 'workspace_id': wid})
                assert not repeated.is_error, str(repeated)
                checked('repeated MCP export bytes are deterministic', repeated.content[0].text == result.content[0].text, True)
                tools = await session.list_tools()
                schema = next(tool.input_schema for tool in tools.tools if tool.name == 'registry__plan_workspace_import')
                checked('generated plan schema has canonical instructions', 'instructions' in json.dumps(schema), True)
                checked('generated plan schema removes legacy skill', '"skill"' in json.dumps(schema), False)
                result = await session.call_tool('registry__plan_workspace_import', {'workspace_id': wid, 'path': {'workspace_id': wid}, 'body': exported})
                assert not result.is_error, str(result)
                print('PASS generated REST canonical export import-plan', flush=True)
    before = request(export_url, headers=bearer)[1]
    for label, headers in rejection_headers(wid):
        status, _ = request(export_url, headers=headers)
        assert status in (401, 403), (label, status)
        status, _ = request(registry_url + '/api/v1/systems', 'POST', {'workspace_id': wid, 'name': 'must-not-persist'}, headers)
        assert status in (401, 403), (label, status)
        checked(label + ' leaves export unchanged', request(export_url, headers=bearer)[1] == before, True)
    checked('wrong Auth service credential', request(auth_url + '/v1/service/workspace-actions/check', 'POST',
        {'subject_id': 'auth0|signed-rest-e2e', 'workspace_id': wid, 'action': 'write'}, {'x-auth-service-key': 'wrong'})[0], 401)


def rejection_headers(wid):
    for label, key, value in [('missing key', 'x-mcp-api-key', None), ('wrong key', 'x-mcp-api-key', 'wrong'),
        ('missing signature', 'x-fideslayer-context-signature', None), ('tampered signature', 'x-fideslayer-context-signature', '0' * 64),
        ('tampered channel', 'x-fideslayer-context-channel', 'api'), ('tampered credential type', 'x-fideslayer-context-credential-type', 'session'),
        ('tampered client', 'x-fideslayer-context-client', 'other-client'),
        ('malformed Authorization no downgrade', 'authorization', 'Basic malformed')]:
        headers = signed('auth0|signed-rest-e2e', wid)
        if value is None: headers.pop(key)
        else: headers[key] = value
        yield label, headers
    yield 'expired signature', signed('auth0|signed-rest-e2e', wid, 61)
    yield 'cross-workspace', signed('auth0|signed-rest-e2e', 'ws_other')
    yield 'nonmember', signed('auth0|stranger', wid)


def check_v2_vector():
    # Pins the v2 header builder to the Gateway Rust vector in create_service_identity_assertion_tests.rs.
    headers = signed_v2_headers(b'test-secret', 'user_123', 'workspace_456', '1725000000', 'nonce-abc')
    checked('v2 signature matches Gateway Rust vector', headers['x-fideslayer-context-signature'], '7a73d6facb101d531ba24695eb72c8871f635a31cb9f1c3a0c731436fe9d73c4')
    named_headers = signed_v2_headers(b'test-secret', 'user_123', 'workspace_456', '1725000000', 'nonce-abc', name='Dana K.', client_name='Claude Code')
    checked('v2 name header is percent-encoded like the Gateway', named_headers['x-fideslayer-context-name'], 'Dana%20K.')
    checked('v2 named signature matches Gateway Rust vector', named_headers['x-fideslayer-context-signature'], '2a05e17d257c16c0a187bcce00ca16d913ec77467f6fea43f10320e44104fa2e')


def main():
    check_v2_vector()
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    for name in ['auth-bin', 'registry-bin', 'gateway-bin', 'postgres-container']:
        parser.add_argument('--' + name, required=True)
    parser.add_argument('--expect-red', action='store_true')
    args = parser.parse_args()
    container = args.postgres_container
    assert 'test' in container, 'Only an explicitly named test postgres is allowed'
    env = json.loads(subprocess.check_output(['docker', 'inspect', container]))[0]['Config']['Env']
    env = dict(entry.split('=', 1) for entry in env)
    dbuser = env['POSTGRES_USER']
    hostport = subprocess.check_output(['docker', 'port', container, '5432']).decode().strip().rsplit(':', 1)[1]
    prefix = 'signed_rest_' + uuid.uuid4().hex
    databases = [prefix + '_auth', prefix + '_registry']
    processes = []
    observer = None
    def sql(query):
        subprocess.run(['docker', 'exec', container, 'psql', '-U', dbuser, '-d', env['POSTGRES_DB'], '-c', query], check=True, stdout=subprocess.DEVNULL)
    with tempfile.TemporaryDirectory(prefix='signed-rest-e2e-') as temp:
        try:
            for db in databases: sql('CREATE DATABASE ' + db)
            ap, rp, gp = port(), port(), port()
            au, ru, gu = [f'http://127.0.0.1:{p}' for p in (ap, rp, gp)]
            private = rsa.generate_private_key(public_exponent=65537, key_size=2048)
            numbers = private.public_key().public_numbers()
            jwks = {'keys': [{'kty': 'RSA', 'kid': 'e2e', 'alg': 'RS256', 'use': 'sig', 'n': b64(numbers.n.to_bytes(256, 'big')), 'e': b64(numbers.e.to_bytes(3, 'big'))}]}
            claims = {'iss': 'https://issuer.example/', 'aud': gu + '/mcp', 'sub': 'auth0|signed-rest-e2e', 'exp': int(time.time()) + 600, 'scope': 'fideslayer:read fideslayer:write'}
            payload = b64(json.dumps({'alg': 'RS256', 'kid': 'e2e'}).encode()) + '.' + b64(json.dumps(claims).encode())
            token = payload + '.' + b64(private.sign(payload.encode(), padding.PKCS1v15(), hashes.SHA256()))
            dburls = [f"postgresql://{dbuser}:{env.get('POSTGRES_PASSWORD', '')}@127.0.0.1:{hostport}/{db}" for db in databases]
            common = {'PATH': os.environ['PATH'], 'HOME': os.environ['HOME'], 'AUTH_SERVICE_URL': au, 'AUTH_SERVICE_API_KEY': 'e2e-service-key', 'RUST_LOG': 'warn'}
            # Registry now validates Flow layout with an isolated Chromium process.
            # Forward only operator-selected renderer paths, never general credentials.
            for key in ('FLOW_BUDGET_CHROMIUM', 'FLOW_BUDGET_FONT_DIR', 'TMPDIR'):
                if key in os.environ:
                    common[key] = os.environ[key]
            observer = RegistryObserver(ru)
            configs = [(args.auth_bin, au, {'AUTH_SERVICE_BIND_ADDR': f'127.0.0.1:{ap}', 'AUTH_SERVICE_DATABASE_URL': dburls[0], 'AUTH0_ISSUER': claims['iss'], 'AUTH0_AUDIENCE': claims['aud'], 'AUTH0_JWKS_JSON': json.dumps(jwks)}),
                (args.registry_bin, ru, {'API_BIND_ADDR': f'127.0.0.1:{rp}', 'API_DATABASE_URL': dburls[1], 'API_ARTIFACTS_DIR': temp, 'MCP_API_KEY': 'e2e-gateway-key', 'MCP_GATEWAY_CONTEXT_SECRET': 'e2e-context-secret'}),
                (args.gateway_bin, gu, {'MCP_GATEWAY_BIND': f'127.0.0.1:{gp}', 'REGISTRY_URL': observer.url, 'MCP_DOWNSTREAM_API_KEY': 'e2e-gateway-key', 'MCP_DOWNSTREAM_CONTEXT_SECRET': 'e2e-context-secret', 'MCP_AUTHORIZATION_SERVER': claims['iss'], 'MCP_RESOURCE_URI': gu + '/mcp', 'MCP_ALLOW_LOOPBACK_HTTP_RESOURCE': 'true'})]
            for binary, url, config in configs:
                log = open(Path(temp) / (Path(binary).name + '.log'), 'w+')
                process = subprocess.Popen([str(Path(binary).resolve())], env={**common, **config}, stdout=log, stderr=log)
                processes.append(process)
                for _ in range(100):
                    try:
                        if request(url + '/health')[0] == 200: break
                    except (OSError, ValueError): pass
                    if process.poll() is not None:
                        log.seek(0)
                        raise RuntimeError(log.read())
                    time.sleep(.1)
                else: raise RuntimeError('health timeout: ' + url)
            try:
                asyncio.run(exercise(au, ru, gu, token, args.expect_red))
                observer.verify()
            except Exception:
                # Print the Registry log before the temp dir is removed.
                try:
                    log_lines = (Path(temp) / (Path(args.registry_bin).name + '.log')).read_text(errors='replace').splitlines()
                    print('\n'.join(log_lines[-40:]), file=sys.stderr)
                except OSError as error:
                    print(f'Registry log unreadable: {error}', file=sys.stderr)
                raise
        finally:
            if observer is not None: observer.close()
            for process in reversed(processes):
                process.terminate()
                process.wait(timeout=10)
            for db in databases: sql('DROP DATABASE IF EXISTS ' + db + ' WITH (FORCE)')


if __name__ == '__main__':
    main()
