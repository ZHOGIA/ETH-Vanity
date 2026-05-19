'use strict';

const { program }  = require('commander');
const { Worker }   = require('worker_threads');
const path         = require('path');
const fs           = require('fs');
const os           = require('os');
const chalk        = require('chalk');

program
  .name('eth-vanity')
  .description('Multi-threaded ETH Vanity Address Generator')
  .version('1.0.0')
  .option('-p, --prefix <hex>',   'Hex pattern that the address must START with (after 0x)', '')
  .option('-s, --suffix <hex>',   'Hex pattern that the address must END with', '')
  .option('-m, --contains <hex>', 'Hex pattern that must appear ANYWHERE in the address (tengah)', '')
  .option('-t, --threads <n>',    'Number of parallel worker threads', String(os.cpus().length))
  .option('-c, --case-sensitive', 'Match against EIP-55 checksummed address (case-sensitive)', false)
  .option('-o, --output <file>',  'Output file for the result (default: .env)', '.env')
  .option('--no-mnemonic',        'Skip BIP-39 mnemonic generation for faster speed')
  .addHelpText('after', `
Examples:
  node index.js -p dead -t 8
  node index.js -s cafe -t 4 -o wallet.env
  node index.js -m 1337 -t 8
  node index.js -p dead -m beef -s cafe -t 16
  node index.js -p 0000 --no-mnemonic -t 12
  node index.js -p DeAd -c -t 8

Notes:
  * Pattern adalah hex character: 0-9 dan a-f
  * Strip "0x" dari pattern -- sudah ditambahkan otomatis
  * Hasil disimpan ke output file (default: .env)
  * JANGAN share private key atau commit file .env ke git
`);

program.parse(process.argv);
const opts = program.opts();

if (!opts.prefix && !opts.suffix && !opts.contains) {
  console.error(chalk.red('\n  Error: specify at least --prefix, --suffix, or --contains\n'));
  program.help();
  process.exit(1);
}

if (opts.prefix.toLowerCase().startsWith('0x'))   opts.prefix   = opts.prefix.slice(2);
if (opts.suffix.toLowerCase().startsWith('0x'))   opts.suffix   = opts.suffix.slice(2);
if (opts.contains.toLowerCase().startsWith('0x')) opts.contains = opts.contains.slice(2);

const HEX_RE = /^[0-9a-fA-F]*$/;

if (opts.prefix   && !HEX_RE.test(opts.prefix))   { console.error(chalk.red('\n  Error: prefix contains non-hex characters\n'));   process.exit(1); }
if (opts.suffix   && !HEX_RE.test(opts.suffix))   { console.error(chalk.red('\n  Error: suffix contains non-hex characters\n'));   process.exit(1); }
if (opts.contains && !HEX_RE.test(opts.contains)) { console.error(chalk.red('\n  Error: contains contains non-hex characters\n')); process.exit(1); }
if (opts.contains && opts.contains.length > 38)   { console.error(chalk.red('\n  Error: --contains terlalu panjang (max 38)\n'));   process.exit(1); }

const threads = parseInt(opts.threads, 10);
if (isNaN(threads) || threads < 1) { console.error(chalk.red('\n  Error: --threads must be a positive integer\n')); process.exit(1); }

const patternLen    = opts.prefix.length + opts.suffix.length + opts.contains.length;
const containsSlots = opts.contains.length > 0 ? (40 - opts.contains.length + 1) : 1;
const difficulty    = Math.pow(16, patternLen) / (opts.contains.length > 0 ? containsSlots : 1);
const avgPerThread  = Math.ceil(difficulty / threads);

const SEP = '  ' + '-'.repeat(51);

console.log('');
console.log(chalk.cyan('  +---------------------------------------------------+'));
console.log(chalk.cyan('  |       ETH  Vanity  Address  Generator             |'));
console.log(chalk.cyan('  +---------------------------------------------------+'));
console.log('');
console.log(chalk.bold('  Configuration'));
console.log(chalk.gray(SEP));
if (opts.prefix)   console.log(chalk.white('  Prefix           : ') + chalk.greenBright('0x' + opts.prefix + '...'));
if (opts.contains) console.log(chalk.white('  Contains (tengah): ') + chalk.greenBright('...' + opts.contains + '...'));
if (opts.suffix)   console.log(chalk.white('  Suffix           : ') + chalk.greenBright('...' + opts.suffix));
console.log(chalk.white('  Threads          : ') + chalk.greenBright(threads));
console.log(chalk.white('  Case-Sensitive   : ') + chalk.greenBright(opts.caseSensitive));
console.log(chalk.white('  Mnemonic         : ') + chalk.greenBright(opts.mnemonic !== false));
console.log(chalk.white('  Output file      : ') + chalk.greenBright(opts.output));
console.log(chalk.gray(SEP));
console.log(chalk.white('  Pattern length   : ') + chalk.yellow(patternLen) + chalk.gray(' hex chars'));
console.log(chalk.white('  Avg difficulty   : ') + chalk.yellow('1 in ' + difficulty.toLocaleString()));
console.log(chalk.white('  ~Attempts/thread : ') + chalk.yellow(avgPerThread.toLocaleString()));
console.log(chalk.gray(SEP));
console.log('');

if (patternLen >= 8) {
  console.log(chalk.yellow('  [!!] Long pattern detected -- this may take a very long time.\n'));
}

console.log(chalk.white('  Searching...') + chalk.gray(' (Ctrl+C to abort)') + '\n');

let totalAttempts = 0;
let found         = false;
const startTime   = Date.now();
const workers     = [];

const progressInterval = setInterval(() => {
  const elapsed = ((Date.now() - startTime) / 1000).toFixed(1);
  const rate    = totalAttempts / Math.max((Date.now() - startTime) / 1000, 0.001);
  process.stdout.write(
    chalk.gray('\r  Attempts: ' + totalAttempts.toLocaleString().padEnd(12) +
    ' | Speed: ' + Math.floor(rate).toLocaleString().padEnd(10) + '/s' +
    ' | Elapsed: ' + elapsed + 's    ')
  );
}, 250);

function stopAllWorkers() {
  clearInterval(progressInterval);
  workers.forEach(w => w.terminate());
}

for (let i = 0; i < threads; i++) {
  const worker = new Worker(path.join(__dirname, 'worker.js'), {
    workerData: {
      prefix:        opts.prefix,
      suffix:        opts.suffix,
      contains:      opts.contains,
      caseSensitive: opts.caseSensitive,
      noMnemonic:    opts.mnemonic === false,
    },
  });

  worker.on('message', (msg) => {
    if (msg.type === 'progress') {
      totalAttempts += msg.attempts;
      return;
    }

    if (msg.found && !found) {
      found = true;
      totalAttempts += msg.attempts;
      stopAllWorkers();

      const elapsed  = ((Date.now() - startTime) / 1000).toFixed(2);
      const avgSpeed = Math.floor(totalAttempts / Math.max(parseFloat(elapsed), 0.001));

      process.stdout.write('\n\n');
      console.log(chalk.greenBright('  [OK] Address found!'));
      console.log(chalk.gray(SEP));
      console.log(chalk.white('  Address     : ') + chalk.bold.greenBright(msg.address));
      console.log(chalk.white('  Private Key : ') + chalk.yellow(msg.privateKey));
      if (msg.mnemonic) {
        console.log(chalk.white('  Mnemonic    : ') + chalk.yellow(msg.mnemonic));
      }
      console.log(chalk.gray(SEP));
      console.log(chalk.white('  Total Attempts : ') + chalk.cyan(totalAttempts.toLocaleString()));
      console.log(chalk.white('  Avg Speed      : ') + chalk.cyan(avgSpeed.toLocaleString() + '/s'));
      console.log(chalk.white('  Time Elapsed   : ') + chalk.cyan(elapsed + 's'));
      console.log('');

      const now   = new Date().toISOString();
      const lines = [
        '# ============================================================',
        '#  ETH Vanity Address - Generated ' + now,
        '# ============================================================',
        '#  Pattern  prefix="' + opts.prefix + '"  contains="' + opts.contains + '"  suffix="' + opts.suffix + '"',
        '#  Attempts ' + totalAttempts.toLocaleString() + '  |  Speed ~' + avgSpeed.toLocaleString() + '/s  |  Time ' + elapsed + 's',
        '# ============================================================',
        '#  WARNING: Keep this file private. NEVER commit to git.',
        '# ============================================================',
        '',
        'ETH_ADDRESS=' + msg.address,
        'ETH_PRIVATE_KEY=' + msg.privateKey,
        msg.mnemonic ? 'ETH_MNEMONIC="' + msg.mnemonic + '"' : null,
        '',
        'ETH_PATTERN_PREFIX=' + opts.prefix,
        opts.contains ? 'ETH_PATTERN_CONTAINS=' + opts.contains : null,
        'ETH_PATTERN_SUFFIX=' + opts.suffix,
        'ETH_GENERATED_AT=' + now,
        'ETH_TOTAL_ATTEMPTS=' + totalAttempts,
      ].filter(line => line !== null).join('\n');

      try {
        fs.writeFileSync(opts.output, lines, { encoding: 'utf8', mode: 0o600 });
        if (process.platform !== 'win32') {
          fs.chmodSync(opts.output, 0o600);
          console.log(chalk.greenBright('  [OK] Saved to: ' + path.resolve(opts.output)));
          console.log(chalk.greenBright('  [OK] Permissions set to 600 (owner read/write only)'));
        } else {
          console.log(chalk.greenBright('  [OK] Saved to: ' + path.resolve(opts.output)));
        }
      } catch (err) {
        console.error(chalk.red('\n  Error writing output file: ' + err.message));
      }

      console.log('');
      console.log(chalk.bgRed.white('  !! SECURITY WARNING !!'));
      console.log(chalk.red('  Never share your private key or mnemonic with anyone.'));
      console.log(chalk.red('  Make sure your .env file is listed in .gitignore.'));
      console.log('');

      process.exit(0);
    }
  });

  worker.on('error', (err) => {
    console.error(chalk.red('\n  Worker ' + i + ' error: ' + err.message));
  });

  worker.on('exit', (code) => {
    if (!found && code !== 0 && code !== null) {
      console.error(chalk.red('\n  Worker ' + i + ' exited with code ' + code));
    }
  });

  workers.push(worker);
}

process.on('SIGINT', () => {
  stopAllWorkers();
  process.stdout.write('\n');
  console.log(chalk.yellow('\n  Aborted. No address was saved.\n'));
  process.exit(0);
});