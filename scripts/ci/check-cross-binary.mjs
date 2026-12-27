#!/usr/bin/env node
// Checks a binary without starting it: right CPU, only libraries the system itself ships, a low enough minimum version
// of macOS or glibc, and an ad-hoc signature for macOS on arm64. Usage: check-cross-binary.mjs <target> <file>
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';

// 11.0, packed as Mach-O stores it: major << 16 | minor << 8 | patch.
const OLDEST_MACOS = 0x000b0000;
const OLDEST_GLIBC = 28; // 2.28, what Node 18 needs
const [target, file] = process.argv.slice(2);
if (!target || !file) {
  console.error('Usage: check-cross-binary.mjs <target> <file>');
  process.exit(2);
}

const version = (packed) => `${packed >>> 16}.${(packed >>> 8) & 255}.${packed & 255}`;
const cString = (bytes, at) => bytes.toString('utf8', at, bytes.indexOf(0, at));

function readMachO(b) {
  if (b.readUInt32LE(0) !== 0xfeedfacf) throw new Error('not a 64-bit Mach-O file');
  const info = { cpu: { 0x0100000c: 'aarch64', 0x01000007: 'x86_64' }[b.readUInt32LE(4)], libraries: [], signature: null };
  for (let i = 0, at = 32; i < b.readUInt32LE(16); i++) {
    const command = b.readUInt32LE(at) & 0x7fffffff;
    // LC_LOAD_DYLIB, LC_LOAD_WEAK_DYLIB, LC_REEXPORT_DYLIB
    if ([0x0c, 0x18, 0x1f].includes(command)) info.libraries.push(cString(b, at + b.readUInt32LE(at + 8)));
    // LC_BUILD_VERSION, LC_VERSION_MIN_MACOSX
    if (command === 0x32) info.minimum = b.readUInt32LE(at + 12);
    if (command === 0x24) info.minimum = b.readUInt32LE(at + 8);
    // LC_CODE_SIGNATURE
    if (command === 0x1d) info.signature = b.readUInt32LE(at + 8);
    at += b.readUInt32LE(at + 4);
  }
  return info;
}

// Number of code pages whose hash differs from the signature's code directory.
function badPages(b, signature) {
  for (let i = 0; i < b.readUInt32BE(signature + 8); i++) {
    const d = signature + b.readUInt32BE(signature + 16 + i * 8);
    if (b.readUInt32BE(d) !== 0xfade0c02 || b[d + 37] !== 2) continue;
    const [hashes, pages, limit, size, page] = [
      d + b.readUInt32BE(d + 16), b.readUInt32BE(d + 28), b.readUInt32BE(d + 32), b[d + 36], 1 << b[d + 39],
    ];
    let bad = 0;
    for (let n = 0; n < pages; n++) {
      const actual = createHash('sha256').update(b.subarray(n * page, Math.min((n + 1) * page, limit))).digest();
      if (!actual.subarray(0, size).equals(b.subarray(hashes + n * size, hashes + (n + 1) * size))) bad++;
    }
    return bad;
  }
  throw new Error('the signature has no SHA-256 code directory');
}

function readPe(b) {
  const pe = b.readUInt32LE(0x3c);
  if (b.toString('latin1', pe, pe + 4) !== 'PE\0\0') throw new Error('not a PE file');
  const optional = pe + 24;
  if (b.readUInt16LE(optional) !== 0x20b) throw new Error('not a 64-bit PE file');
  const sections = optional + b.readUInt16LE(pe + 20);
  const offset = (rva) => {
    for (let i = 0; i < b.readUInt16LE(pe + 6); i++) {
      const s = sections + i * 40;
      const start = b.readUInt32LE(s + 12);
      if (rva >= start && rva < start + b.readUInt32LE(s + 16)) return rva - start + b.readUInt32LE(s + 20);
    }
    throw new Error(`address 0x${rva.toString(16)} is in no section`);
  };
  const libraries = [];
  const imports = b.readUInt32LE(optional + 120);
  for (let at = offset(imports); b.readUInt32LE(at + 12) !== 0; at += 20) {
    libraries.push(cString(b, offset(b.readUInt32LE(at + 12))));
  }
  return { cpu: { 0xaa64: 'aarch64', 0x8664: 'x86_64' }[b.readUInt16LE(pe + 4)], libraries };
}

function readElf(b) {
  if (b.readUInt32BE(0) !== 0x7f454c46 || b[4] !== 2 || b[5] !== 1) throw new Error('not a 64-bit little-endian ELF file');
  const table = Number(b.readBigUInt64LE(0x28));
  const section = (i) => {
    const at = table + i * b.readUInt16LE(0x3a);
    return {
      type: b.readUInt32LE(at + 4), offset: Number(b.readBigUInt64LE(at + 24)), size: Number(b.readBigUInt64LE(at + 32)),
      link: b.readUInt32LE(at + 40), count: b.readUInt32LE(at + 44),
    };
  };
  const info = { cpu: { 183: 'aarch64', 62: 'x86_64' }[b.readUInt16LE(18)], libraries: [], versions: [], loader: '' };
  // PT_INTERP: the loader a file that is not static starts through.
  const programs = Number(b.readBigUInt64LE(0x20));
  for (let i = 0; i < b.readUInt16LE(0x38); i++) {
    const at = programs + i * b.readUInt16LE(0x36);
    if (b.readUInt32LE(at) === 3) info.loader = cString(b, Number(b.readBigUInt64LE(at + 8)));
  }
  for (let i = 0; i < b.readUInt16LE(0x3c); i++) {
    const s = section(i);
    const text = (at) => cString(b, section(s.link).offset + at);
    // SHT_DYNAMIC: every DT_NEEDED entry is a library.
    for (let at = s.offset; s.type === 6 && at < s.offset + s.size; at += 16) {
      if (b.readBigUInt64LE(at) === 1n) info.libraries.push(text(Number(b.readBigUInt64LE(at + 8))));
    }
    // SHT_GNU_verneed: the symbol versions each library must have.
    for (let n = 0, at = s.offset; s.type === 0x6ffffffe && n < s.count; n++) {
      for (let k = 0, entry = at + b.readUInt32LE(at + 8); k < b.readUInt16LE(at + 2); k++) {
        info.versions.push(text(b.readUInt32LE(entry + 8)));
        entry += b.readUInt32LE(entry + 12);
      }
      at += b.readUInt32LE(at + 12);
    }
  }
  return info;
}

const bytes = readFileSync(file);
const [system, read, allowed] = target.endsWith('-apple-darwin')
  ? ['mac', readMachO, /^\/usr\/lib\/lib(System\.B|iconv\.2|charset\.1)\.dylib$/]
  : target.includes('-linux-')
    ? ['linux', readElf, /^(lib(c|m|dl|rt|pthread|gcc_s)\.so\.\d+|ld-linux-(x86-64|aarch64)\.so\.\d)$/]
    : ['windows', readPe, /^(kernel32|ntdll|advapi32|bcrypt|bcryptprimitives|combase|ole32|shell32|userenv|ws2_32|ucrtbase|api-ms-win-[a-z0-9-]+)\.dll$/i];
const info = read(bytes);
const problems = [];

if (info.cpu !== target.split('-')[0]) problems.push(`built for ${info.cpu}, expected ${target.split('-')[0]}`);

const foreign = info.libraries.filter((name) => !allowed.test(name));
if (foreign.length) problems.push(`needs ${foreign.join(', ')}`);
if (target.endsWith('-musl')) {
  const needed = [info.loader, ...info.libraries].filter(Boolean);
  if (needed.length) problems.push(`is not static, it needs ${needed.join(', ')}`);
} else if (!info.libraries.length) problems.push('no library is listed, so the file was not read correctly');

if (system === 'linux') {
  // Such as GLIBC_ABI_DT_RELR, which only glibc 2.36 and newer offer.
  const unknown = info.versions.filter((name) => name.startsWith('GLIBC_') && !/^GLIBC_2\.\d+(\.\d+)?$/.test(name));
  if (unknown.length) problems.push(`needs ${unknown.join(', ')}, which glibc 2.${OLDEST_GLIBC} may not have`);
  const newest = Math.max(0, ...info.versions.map((name) => Number(/^GLIBC_2\.(\d+)/.exec(name)?.[1] ?? 0)));
  if (newest > OLDEST_GLIBC) problems.push(`needs glibc 2.${newest}, expected 2.${OLDEST_GLIBC} or older`);
}

if (system === 'mac') {
  if (info.minimum === undefined) problems.push('does not say which macOS it needs');
  else if (info.minimum > OLDEST_MACOS) {
    problems.push(`needs macOS ${version(info.minimum)}, expected ${version(OLDEST_MACOS)} or older`);
  }
  if (info.signature !== null) {
    const bad = badPages(bytes, info.signature);
    if (bad) problems.push(`${bad} pages do not match the signature`);
  } else if (info.cpu === 'aarch64') problems.push('has no signature, so Apple Silicon refuses to start it');
}

if (problems.length) {
  for (const problem of problems) console.error(`::error title=${target}::${file} ${problem}`);
  process.exit(1);
}
console.log(`${target}: ${file} is fine (${bytes.length} bytes, libraries: ${info.libraries.join(', ') || 'none'})`);
