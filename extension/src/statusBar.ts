import * as childProcess from 'node:child_process';
import * as vscode from 'vscode';

export function createStatusBar() {
  return vscode.window.createStatusBarItem(vscode.StatusBarAlignment.Left, 25);
}

type StatusResult = {
  phase: number;
  auto_detect?: {
    selected_model?: string;
    detected_provider?: string | null;
  };
};

export function refreshStatusBar(statusBar: vscode.StatusBarItem) {
  const cwd = vscode.workspace.workspaceFolders?.[0]?.uri.fsPath;
  childProcess.execFile('phasegate', ['status', '--json'], { cwd }, (error, stdout) => {
    if (error) {
      statusBar.text = 'PhaseGate';
      statusBar.tooltip = 'PhaseGate is available when this workspace is initialized';
      return;
    }
    try {
      const status = JSON.parse(stdout) as StatusResult;
      const model = status.auto_detect?.selected_model ?? 'auto';
      statusBar.text = `PhaseGate P${status.phase} ${model}`;
      statusBar.tooltip = status.auto_detect?.detected_provider
        ? `Provider: ${status.auto_detect.detected_provider}`
        : 'Auto-detect enabled';
    } catch {
      statusBar.text = 'PhaseGate';
    }
  });
}
