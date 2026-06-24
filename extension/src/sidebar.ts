import * as fs from 'node:fs';
import * as path from 'node:path';
import * as vscode from 'vscode';

export class PhaseGateSidebar
  implements vscode.TreeDataProvider<vscode.TreeItem>, vscode.Disposable
{
  private readonly emitter = new vscode.EventEmitter<void>();
  readonly onDidChangeTreeData = this.emitter.event;

  getTreeItem(element: vscode.TreeItem): vscode.TreeItem {
    return element;
  }

  getChildren(): vscode.ProviderResult<vscode.TreeItem[]> {
    const root = vscode.workspace.workspaceFolders?.[0]?.uri.fsPath;
    if (!root) {
      return [];
    }
    const contractsPath = path.join(root, '.phasegate', 'contracts.json');
    if (!fs.existsSync(contractsPath)) {
      return [new vscode.TreeItem('Run phasegate init')];
    }
    const snapshot = JSON.parse(fs.readFileSync(contractsPath, 'utf8'));
    return Object.keys(snapshot.symbols ?? {}).map((symbol) => new vscode.TreeItem(symbol));
  }

  dispose() {
    this.emitter.dispose();
  }
}
