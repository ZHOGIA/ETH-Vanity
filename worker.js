'use strict';

/**
 * worker.js — ETH Vanity Address Generator Worker Thread
 *
 * Runs in a separate thread. Generates random Ethereum wallets and checks
 * whether the address matches the requested prefix and/or suffix pattern.
 * Reports progress deltas back to the main thread via postMessage, then
 * sends the found wallet data and exits the loop.
 */

const { workerData, parentPort } = require('worker_threads');
const { Wallet }                 = require('ethers');
const { randomBytes }            = require('crypto');

const { prefix, suffix, contains, caseSensitive, noMnemonic } = workerData;

// Pre-normalise patterns once — avoids repeated .toLowerCase() inside the loop
const normPrefix    = caseSensitive ? (prefix   || '') : (prefix   || '').toLowerCase();
const normSuffix    = caseSensitive ? (suffix   || '') : (suffix   || '').toLowerCase();
const normContains  = caseSensitive ? (contains || '') : (contains || '').toLowerCase();

const REPORT_EVERY = 1000; // report progress every N attempts

let totalCount = 0; // total attempts in this worker
let reported   = 0; // how many have already been reported to main thread

while (true) {
  // ── Generate wallet ────────────────────────────────────────────────────────
  let wallet;
  if (noMnemonic) {
    // Faster: derive wallet directly from raw random bytes (no BIP-39 path)
    wallet = new Wallet('0x' + randomBytes(32).toString('hex'));
  } else {
    wallet = Wallet.createRandom();
  }

  totalCount++;

  // ── Address normalisation ──────────────────────────────────────────────────
  // wallet.address is always the EIP-55 checksummed form from ethers.
  // Strip leading "0x" before comparing.
  const addrHex = caseSensitive
    ? wallet.address.slice(2)             // keep original checksum casing
    : wallet.address.slice(2).toLowerCase();

  // ── Pattern match ──────────────────────────────────────────────────────────
  let matched = true;
  if (normPrefix   && !addrHex.startsWith(normPrefix))   matched = false;
  if (matched && normSuffix   && !addrHex.endsWith(normSuffix))     matched = false;
  if (matched && normContains && !addrHex.includes(normContains))   matched = false;

  // ── Found! ─────────────────────────────────────────────────────────────────
  if (matched) {
    parentPort.postMessage({
      found:      true,
      address:    wallet.address,
      privateKey: wallet.privateKey,
      mnemonic:   noMnemonic ? null : (wallet.mnemonic?.phrase ?? null),
      attempts:   totalCount - reported, // unreported attempts
    });
    break;
  }

  // ── Periodic progress report ───────────────────────────────────────────────
  if (totalCount - reported >= REPORT_EVERY) {
    const delta = totalCount - reported;
    parentPort.postMessage({ type: 'progress', attempts: delta });
    reported = totalCount;
  }
}
