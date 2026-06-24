import * as childProcess from 'node:child_process';
import * as vscode from 'vscode';

type PhaseGateIssue = {
  line: number | null;
  severity: 'error' | 'warning' | string;
  message: string;
};

type PhaseGateResult = {
  passed: boolean;
  issues: PhaseGateIssue[];
};

export async function refreshDiagnostics(
  document: vscode.TextDocument,
  diagnostics: vscode.DiagnosticCollection,
) {
  if (document.uri.scheme !== 'file') {
    return;
  }
  await verifyDocument(document, diagnostics);
}

export async function verifyDocument(
  document: vscode.TextDocument,
  diagnostics: vscode.DiagnosticCollection,
) {
  const result = await runPhaseGate(document.uri.fsPath);
  const items = result.issues.map((issue) => {
    const line = Math.max((issue.line ?? 1) - 1, 0);
    const range = new vscode.Range(line, 0, line, Number.MAX_SAFE_INTEGER);
    const severity =
      issue.severity === 'warning'
        ? vscode.DiagnosticSeverity.Warning
        : vscode.DiagnosticSeverity.Error;
    return new vscode.Diagnostic(range, issue.message, severity);
  });
  diagnostics.set(document.uri, items);
}

function runPhaseGate(filepath: string): Promise<PhaseGateResult> {
  return new Promise((resolve) => {
    childProcess.execFile('phasegate', ['verify', filepath, '--json'], (error, stdout) => {
      try {
        resolve(JSON.parse(stdout) as PhaseGateResult);
      } catch {
        resolve({
          passed: false,
          issues: [{ line: null, severity: 'error', message: error?.message ?? 'PhaseGate failed' }],
        });
      }
    });
  });
}
