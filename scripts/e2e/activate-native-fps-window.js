// DESCRIPTION: Activate the unique native FPS e2e window through KWin.

const prefix = "codex-fast-ui native fps e2e ";
const matches = workspace.windowList().filter((window) => window.caption.startsWith(prefix));

if (matches.length !== 1) {
    console.warn(`native-fps-e2e activation failed matches=${matches.length}`);
} else {
    const target = matches[0];
    workspace.raiseWindow(target);
    workspace.activeWindow = target;
    if (workspace.activeWindow === target) {
        console.info(`native-fps-e2e activated caption=${target.caption} pid=${target.pid}`);
    } else {
        console.warn(`native-fps-e2e activation failed caption=${target.caption}`);
    }
}
