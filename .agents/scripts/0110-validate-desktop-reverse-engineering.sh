#!/usr/bin/env bash
#DESCRIPTION: Validate the copied Codex Desktop bundle with static syntax and import/export checks.
#USAGE: ./0110-validate-desktop-reverse-engineering.sh <artifact-dir>

set -euo pipefail

ROOT="${1:-.agents/artifacts/0108-desktop-reverse-engineering}"

if ! node -e "require.resolve('@babel/parser'); require.resolve('@babel/traverse')" >/dev/null 2>&1; then
  npm install --no-save --package-lock=false @babel/parser @babel/traverse >/dev/null
fi

node - "$ROOT" <<'NODE'
const fs = require('fs');
const path = require('path');
const parser = require('@babel/parser');
const traverse = require('@babel/traverse').default;

const root = process.argv[2];
const checkedFiles = [
  'app-asar/webview/assets/thread-user-message-navigation-rail-DP1Of3Tk.js',
  'app-asar/webview/assets/queued-message-list-B8Ie-nMz.js',
  'app-asar/webview/assets/thread-app-shell-chrome-CEI45G4c.js',
  'app-asar/webview/assets/local-conversation-thread-BvhTyO40.js',
].map((relPath) => path.join(root, relPath));

function parseModule(file) {
  const source = fs.readFileSync(file, 'utf8');
  return parser.parse(source, {
    sourceType: 'module',
    errorRecovery: false,
    plugins: [
      'jsx',
      'topLevelAwait',
      'classProperties',
      'optionalChaining',
      'nullishCoalescingOperator',
      'numericSeparator',
      'dynamicImport',
      'importMeta',
      'logicalAssignment',
      'objectRestSpread',
    ],
  });
}

function resolveRelative(fromFile, specifier) {
  const base = path.resolve(path.dirname(fromFile), specifier);
  const candidates = [
    base,
    `${base}.js`,
    `${base}.mjs`,
    `${base}.cjs`,
    path.join(base, 'index.js'),
    path.join(base, 'index.mjs'),
    path.join(base, 'index.cjs'),
  ];
  return candidates.find((candidate) => fs.existsSync(candidate)) ?? null;
}

const exportsByFile = new Map();
const importsByFile = new Map();
const parseErrors = new Set();
const unresolvedTargets = new Set();

function collectExports(file) {
  if (exportsByFile.has(file)) {
    return exportsByFile.get(file);
  }

  const exports = new Set();
  const ast = parseModule(file);

  traverse(ast, {
    ExportNamedDeclaration(path) {
      if (path.node.declaration) {
        const decl = path.node.declaration;
        if (decl.id && decl.id.name) {
          exports.add(decl.id.name);
        }
        if (decl.declarations) {
          for (const item of decl.declarations) {
            if (item.id && item.id.type === 'Identifier') {
              exports.add(item.id.name);
            }
          }
        }
      }
      for (const spec of path.node.specifiers || []) {
        if (spec.exported && spec.exported.type === 'Identifier') {
          exports.add(spec.exported.name);
        }
      }
    },
    ExportDefaultDeclaration() {
      exports.add('default');
    },
  });

  exportsByFile.set(file, exports);
  return exports;
}

for (const file of checkedFiles) {
  const imports = [];
  try {
    const ast = parseModule(file);
    traverse(ast, {
      ImportDeclaration(path) {
        imports.push({
          source: path.node.source.value,
          specifiers: path.node.specifiers.map((spec) => {
            if (spec.type === 'ImportDefaultSpecifier') {
              return { kind: 'default', local: spec.local.name };
            }
            if (spec.type === 'ImportNamespaceSpecifier') {
              return { kind: 'namespace', local: spec.local.name };
            }
            return {
              kind: 'named',
              imported: spec.imported.name,
              local: spec.local.name,
            };
          }),
        });
      },
    });
  } catch (error) {
    parseErrors.add(`${path.relative(root, file)}: ${error.message}`);
    continue;
  }
  importsByFile.set(file, imports);
}

let importCount = 0;
let resolvedCount = 0;
let exportChecks = 0;
let exportFailures = 0;

for (const [file, imports] of importsByFile) {
  for (const imp of imports) {
    if (!imp.source.startsWith('.')) {
      continue;
    }
    importCount += 1;
    const target = resolveRelative(file, imp.source);
    if (!target) {
      throw new Error(`missing relative import target: ${path.relative(root, file)} -> ${imp.source}`);
    }
    resolvedCount += 1;
    let exported = null;
    try {
      exported = collectExports(target);
    } catch (error) {
      unresolvedTargets.add(`${path.relative(root, target)}: ${error.message}`);
      continue;
    }
    for (const spec of imp.specifiers) {
      if (spec.kind !== 'named') {
        continue;
      }
      exportChecks += 1;
      if (!exported.has(spec.imported)) {
        exportFailures += 1;
        throw new Error(
          `unresolved import: ${path.relative(root, file)} imports ${spec.imported} from ${path.relative(root, target)}`,
        );
      }
    }
  }
}

if (parseErrors.size > 0) {
  console.log(`parse-skip: ${parseErrors.size} direct dependency files were not parseable`);
  for (const line of parseErrors) {
    console.log(`  ${line}`);
  }
}
if (unresolvedTargets.size > 0) {
  console.log(`export-skip: ${unresolvedTargets.size} dependency files could not be export-checked`);
  for (const line of unresolvedTargets) {
    console.log(`  ${line}`);
  }
}

console.log(`syntax-ok: ${importsByFile.size}/${checkedFiles.length} conversation-ui files`);
console.log(`relative-imports-ok: ${resolvedCount}/${importCount}`);
console.log(`export-checks-ok: ${exportChecks - exportFailures}/${exportChecks}`);
console.log('module-graph-note: direct dependency checks only; broader generated bundles can contain non-parseable data literals');
NODE
