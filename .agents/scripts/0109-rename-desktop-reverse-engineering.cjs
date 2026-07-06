#!/usr/bin/env node
/*
#DESCRIPTION: Scope-aware renamer for the copied Codex Desktop conversation-ui bundle.
#USAGE: npx -y -p @babel/parser -p @babel/traverse node .agents/scripts/0109-rename-desktop-reverse-engineering.cjs <artifact-dir>
*/

const fs = require('fs');
const path = require('path');
const { execSync } = require('child_process');

function ensureDependencies() {
  try {
    require.resolve('@babel/parser');
    require.resolve('@babel/traverse');
  } catch {
    execSync('npm install --no-save --package-lock=false @babel/parser @babel/traverse', {
      stdio: 'inherit',
    });
  }
}

ensureDependencies();

const parser = require('@babel/parser');
const traverse = require('@babel/traverse').default;

const ARTIFACT_ROOT = process.argv[2];

if (!ARTIFACT_ROOT) {
  console.error('usage: rename-desktop-reverse-engineering <artifact-dir>');
  process.exit(1);
}

const RENAME_MAP = new Map([
  [
    'app-asar/webview/assets/thread-user-message-navigation-rail-DP1Of3Tk.js',
    new Map([
      ['Ve', 'ThreadUserMessageNavigationRailShell'],
      ['He', 'ThreadUserMessageNavigationRailList'],
    ]),
  ],
  [
    'app-asar/webview/assets/queued-message-list-B8Ie-nMz.js',
    new Map([
      ['G', 'QueuedMessageList'],
      ['Se', 'getQueuedMessageId'],
      ['K', 'QueuedMessageRow'],
      ['q', 'createQueuedMessageReorderProps'],
    ]),
  ],
  [
    'app-asar/webview/assets/thread-app-shell-chrome-CEI45G4c.js',
    new Map([
      ['On', 'ThreadPanelTabActions'],
      ['Mn', 'getArtifactKey'],
      ['Nn', 'getArtifactLabel'],
      ['Pn', 'getArtifactTarget'],
      ['Fn', 'formatWebsiteTargetLabel'],
      ['Ln', 'ThreadArtifactIcon'],
      ['Bn', 'ThreadSidePanelTabMenu'],
      ['Un', 'ToolbarIconButton'],
      ['qn', 'ThreadOpenTargetActions'],
      ['xr', 'ThreadAppShellChrome'],
      ['Sr', 'ThreadRightPanel'],
      ['Cr', 'ThreadBottomPanel'],
      ['wr', 'ThreadPanelTabMenuButton'],
      ['Tr', 'ThreadBottomPanelLauncherMenuItem'],
      ['Er', 'ThreadSidePanel'],
      ['Dr', 'BrowserConversationTabs'],
      ['Or', 'scrollBottomPanelTabIntoView'],
    ]),
  ],
  [
    'app-asar/webview/assets/local-conversation-thread-BvhTyO40.js',
    new Map([
      ['Mf', 'loadThreadUserMessageNavigationRail'],
    ]),
  ],
]);

const PARSER_OPTIONS = {
  sourceType: 'module',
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
};

function parseFile(source, filename) {
  return parser.parse(source, { ...PARSER_OPTIONS, sourceFilename: filename });
}

function collectBindingEdits(ast, renamePairs, relPath) {
  const edits = [];

  traverse(ast, {
    Program(programPath) {
      for (const [oldName, newName] of renamePairs) {
        const binding = programPath.scope.getBinding(oldName);
        if (!binding) {
          continue;
        }

        const nodes = [binding.identifier, ...binding.referencePaths.map((ref) => ref.node)];
        for (const node of nodes) {
          if (!node || node.type !== 'Identifier' || typeof node.start !== 'number' || typeof node.end !== 'number') {
            continue;
          }
          if (node.name !== oldName) {
            continue;
          }
          edits.push({ start: node.start, end: node.end, text: newName });
        }
      }
      programPath.stop();
    },
  });

  return edits.sort((a, b) => b.start - a.start || b.end - a.end);
}

function applyEdits(source, edits) {
  let result = source;
  for (const edit of edits) {
    result = `${result.slice(0, edit.start)}${edit.text}${result.slice(edit.end)}`;
  }
  return result;
}

for (const [relPath, renamePairs] of RENAME_MAP) {
  const filePath = path.join(ARTIFACT_ROOT, relPath);
  const source = fs.readFileSync(filePath, 'utf8');
  const ast = parseFile(source, relPath);
  const edits = collectBindingEdits(ast, renamePairs, relPath);
  if (edits.length === 0) {
    continue;
  }
  const updated = applyEdits(source, edits);
  fs.writeFileSync(filePath, updated);
  console.log(`${relPath}: ${edits.length} identifier replacements`);
}
