import * as vscode from 'vscode';
import { refreshDiagnostics, verifyDocument } from './diagnostics';
import { PhaseGateSidebar } from './sidebar';
import { createStatusBar, refreshStatusBar } from './statusBar';

export function activate(context: vscode.ExtensionContext) {
  const diagnostics = vscode.languages.createDiagnosticCollection('phasegate');
  const statusBar = createStatusBar();
  const sidebar = new PhaseGateSidebar();

  context.subscriptions.push(diagnostics, statusBar, sidebar);
  context.subscriptions.push(
    vscode.window.registerTreeDataProvider('phasegate.contracts', sidebar),
    vscode.commands.registerCommand('phasegate.verify', async () => {
      const editor = vscode.window.activeTextEditor;
      if (editor) {
        await verifyDocument(editor.document, diagnostics);
      }
    }),
    vscode.commands.registerCommand('phasegate.status', async () => {
      const terminal = vscode.window.createTerminal('PhaseGate');
      terminal.sendText('phasegate status');
      terminal.show();
    }),
    vscode.workspace.onDidSaveTextDocument((document) => refreshDiagnostics(document, diagnostics)),
  );

  refreshStatusBar(statusBar);
  statusBar.command = 'phasegate.status';
  statusBar.show();
}

export function deactivate() {}
