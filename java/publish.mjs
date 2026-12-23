// Maven Central Publisher API, used only by the protected tag job. No runtime dependency.
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { appendFileSync, copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

export function requireTag(tag, version) {
  if (tag !== `v${version}`) throw new Error(`Publication tag must be v${version}`);
}

export function requireSecrets(environment) {
  const missing = ['MAVEN_CENTRAL_USERNAME', 'MAVEN_CENTRAL_PASSWORD',
    'MAVEN_GPG_PRIVATE_KEY', 'MAVEN_GPG_PASSPHRASE'].filter((name) => !environment[name]?.trim());
  if (missing.length) throw new Error(`Missing maven-central secrets: ${missing.join(', ')}`);
}

export async function centralExists(version, request = fetch) {
  const response = await request(`https://repo.maven.apache.org/maven2/com/ricemath/ricemath-padic/${version}/ricemath-padic-${version}.pom`,
    { method: 'HEAD', signal: AbortSignal.timeout(30000) });
  if (response.status === 200) return true;
  if (response.status === 404) return false;
  throw new Error(`Maven Central lookup failed (HTTP ${response.status}); publication stopped`);
}

function run(command, args, options = {}) {
  const result = spawnSync(command, args, { encoding: 'utf8', ...options });
  // Never echo gpg input, its environment or output, which may contain key details.
  if (result.error || result.status !== 0) throw new Error(`${command} failed during Maven bundle preparation`);
}

async function publish(version) {
  requireSecrets(process.env);
  const work = mkdtempSync('java/target/central-');
  const gnupg = path.resolve(work, 'gnupg');
  mkdirSync(gnupg, { mode: 0o700 });
  const environment = { ...process.env, GNUPGHOME: gnupg };
  try {
    run('gpg', ['--batch', '--import'], { env: environment, input: process.env.MAVEN_GPG_PRIVATE_KEY });
    const coordinate = `com/ricemath/ricemath-padic/${version}`;
    const root = path.resolve(work, 'repository');
    const directory = path.join(root, coordinate);
    mkdirSync(directory, { recursive: true });
    const stem = `ricemath-padic-${version}`;
    const files = [`${stem}.pom`, `${stem}.jar`, `${stem}-sources.jar`, `${stem}-javadoc.jar`];
    copyFileSync('java/pom.xml', path.join(directory, files[0]));
    for (const file of files.slice(1)) copyFileSync(`java/target/${file}`, path.join(directory, file));
    for (const file of files) {
      const full = path.join(directory, file);
      run('gpg', ['--batch', '--yes', '--pinentry-mode', 'loopback', '--passphrase-fd', '0',
        '--armor', '--detach-sign', full], { env: environment, input: `${process.env.MAVEN_GPG_PASSPHRASE}\n` });
      for (const signed of [full, `${full}.asc`]) {
        const content = readFileSync(signed);
        for (const algorithm of ['md5', 'sha1', 'sha256', 'sha512']) {
          writeFileSync(`${signed}.${algorithm}`, createHash(algorithm).update(content).digest('hex'));
        }
      }
    }
    const bundle = path.resolve(work, 'bundle.zip');
    run('jar', ['--create', '--no-manifest', '--file', bundle, '-C', root, 'com']);
    const body = new FormData();
    body.append('bundle', new Blob([readFileSync(bundle)], { type: 'application/zip' }), 'bundle.zip');
    const token = Buffer.from(`${process.env.MAVEN_CENTRAL_USERNAME}:${process.env.MAVEN_CENTRAL_PASSWORD}`).toString('base64');
    const response = await fetch('https://central.sonatype.com/api/v1/publisher/upload?publishingType=AUTOMATIC', {
      method: 'POST', headers: { Authorization: `Bearer ${token}` }, body,
      signal: AbortSignal.timeout(120000),
    });
    if (!response.ok) throw new Error(`Maven Central upload failed (HTTP ${response.status})`);
    console.log('Maven Central accepted the signed deployment for automatic validation and publication.');
  } finally {
    run('gpgconf', ['--kill', 'gpg-agent'], { env: environment });
    rmSync(work, { recursive: true, force: true });
  }
}

async function main() {
  const pom = readFileSync('java/pom.xml', 'utf8');
  const version = pom.match(/<version>([^<]+)<\/version>/)?.[1];
  if (!version || !/^\d+\.\d+\.\d+(?:[-.][A-Za-z0-9.-]+)?$/.test(version)) throw new Error('Invalid Maven version');
  requireTag(process.env.GITHUB_REF_NAME, version);
  const exists = await centralExists(version);
  if (process.argv[2] === '--check') {
    appendFileSync(process.env.GITHUB_OUTPUT, `exists=${exists}\n`);
    console.log(exists ? `Version ${version} is already on Maven Central; skipping publication.` : `Version ${version} is absent from Maven Central.`);
  } else if (process.argv[2] === '--publish') {
    if (exists) { console.log(`Version ${version} is already published; nothing to do.`); return; }
    await publish(version);
  } else throw new Error('Use --check or --publish');
}

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) {
  main().catch((error) => { console.error(`::error::${error.message}`); process.exitCode = 1; });
}
