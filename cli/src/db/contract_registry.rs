use crate::contracts::extractor::Contract;
use anyhow::Result;
use rusqlite::{params, Connection, OptionalExtension};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

pub struct ContractRegistry {
    connection: Connection,
}

#[derive(Debug)]
pub struct RegistryStats {
    pub contracts: i64,
    pub files: i64,
    pub frozen_files: i64,
    pub recent_hallucinations: i64,
}

#[derive(Debug)]
#[allow(dead_code)]
pub struct FileRecord {
    pub filepath: String,
    pub phase_origin: u32,
    pub is_writable: i64,
    pub content_hash: String,
}

impl ContractRegistry {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        Ok(Self {
            connection: Connection::open(path)?,
        })
    }

    pub fn initialize_schema(&self) -> Result<()> {
        self.connection.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS contracts (
              symbol_name TEXT NOT NULL,
              symbol_type TEXT NOT NULL,
              file_path TEXT NOT NULL,
              phase_origin INTEGER NOT NULL,
              signature TEXT NOT NULL,
              params_json TEXT,
              returns_type TEXT,
              exceptions_json TEXT,
              hash TEXT NOT NULL,
              embedding BLOB,
              created_at TEXT DEFAULT (datetime('now')),
              PRIMARY KEY (symbol_name, phase_origin)
            );
            CREATE INDEX IF NOT EXISTS idx_contracts_phase ON contracts(phase_origin);
            CREATE INDEX IF NOT EXISTS idx_contracts_type ON contracts(symbol_type);

            CREATE TABLE IF NOT EXISTS file_ledger (
              file_id TEXT PRIMARY KEY,
              filepath TEXT NOT NULL UNIQUE,
              phase_origin INTEGER NOT NULL,
              is_writable INTEGER DEFAULT 1,
              content_hash TEXT NOT NULL,
              file_size INTEGER,
              created_at TEXT DEFAULT (datetime('now')),
              locked_at TEXT,
              version INTEGER DEFAULT 1
            );
            CREATE INDEX IF NOT EXISTS idx_ledger_phase ON file_ledger(phase_origin);
            CREATE INDEX IF NOT EXISTS idx_ledger_writable ON file_ledger(is_writable);

            CREATE TABLE IF NOT EXISTS hallucination_log (
              id INTEGER PRIMARY KEY AUTOINCREMENT,
              symbol_name TEXT NOT NULL,
              phase INTEGER NOT NULL,
              model TEXT,
              error_type TEXT NOT NULL,
              message TEXT,
              suggestion TEXT,
              resolved INTEGER DEFAULT 0,
              created_at TEXT DEFAULT (datetime('now'))
            );
            CREATE INDEX IF NOT EXISTS idx_hallucination_symbol ON hallucination_log(symbol_name);
            CREATE INDEX IF NOT EXISTS idx_hallucination_model ON hallucination_log(model);

            CREATE TABLE IF NOT EXISTS phase_transitions (
              id INTEGER PRIMARY KEY AUTOINCREMENT,
              from_phase INTEGER,
              to_phase INTEGER,
              files_frozen INTEGER,
              contracts_extracted INTEGER,
              triggered_by TEXT DEFAULT 'human',
              status TEXT DEFAULT 'SUCCESS',
              created_at TEXT DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS context_injections (
              id INTEGER PRIMARY KEY AUTOINCREMENT,
              injection_type TEXT NOT NULL,
              content_hash TEXT,
              turn_number INTEGER,
              created_at TEXT DEFAULT (datetime('now'))
            );
            ",
        )?;
        Ok(())
    }

    pub fn record_files(
        &self,
        root: &Path,
        files: &[PathBuf],
        phase: u32,
        is_writable: bool,
    ) -> Result<()> {
        for file in files {
            let content = fs::read(file)?;
            let relative = file
                .strip_prefix(root)
                .unwrap_or(file)
                .to_string_lossy()
                .replace('\\', "/");
            let hash = hex_hash(&content);
            let id = hex_hash(relative.as_bytes());
            self.connection.execute(
                "
                INSERT INTO file_ledger
                  (file_id, filepath, phase_origin, is_writable, content_hash, file_size, locked_at, version)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, datetime('now'), 1)
                ON CONFLICT(filepath) DO UPDATE SET
                  phase_origin = excluded.phase_origin,
                  is_writable = excluded.is_writable,
                  content_hash = excluded.content_hash,
                  file_size = excluded.file_size,
                  locked_at = datetime('now'),
                  version = file_ledger.version + 1
                ",
                params![
                    id,
                    relative,
                    phase,
                    if is_writable { 1 } else { 0 },
                    hash,
                    content.len() as i64
                ],
            )?;
        }
        Ok(())
    }

    pub fn upsert_contracts(&self, contracts: &[Contract]) -> Result<()> {
        for contract in contracts {
            self.connection.execute(
                "
                INSERT INTO contracts
                  (symbol_name, symbol_type, file_path, phase_origin, signature, params_json, returns_type, exceptions_json, hash)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
                ON CONFLICT(symbol_name, phase_origin) DO UPDATE SET
                  symbol_type = excluded.symbol_type,
                  file_path = excluded.file_path,
                  signature = excluded.signature,
                  params_json = excluded.params_json,
                  returns_type = excluded.returns_type,
                  exceptions_json = excluded.exceptions_json,
                  hash = excluded.hash
                ",
                params![
                    contract.symbol_name,
                    contract.symbol_type,
                    contract.file_path,
                    contract.phase_origin,
                    contract.signature,
                    serde_json::to_string(&contract.params)?,
                    contract.returns_type,
                    "[]",
                    contract.hash
                ],
            )?;
        }
        Ok(())
    }

    pub fn contract(&self, symbol_name: &str) -> Result<Option<Contract>> {
        self.connection
            .query_row(
                "
                SELECT symbol_name, symbol_type, file_path, phase_origin, signature, params_json, returns_type, hash
                FROM contracts
                WHERE symbol_name = ?1
                ORDER BY phase_origin ASC
                LIMIT 1
                ",
                [symbol_name],
                |row| {
                    let params_json: String = row.get(5)?;
                    Ok(Contract {
                        symbol_name: row.get(0)?,
                        symbol_type: row.get(1)?,
                        file_path: row.get(2)?,
                        phase_origin: row.get::<_, i64>(3)? as u32,
                        signature: row.get(4)?,
                        params: serde_json::from_str(&params_json).unwrap_or_default(),
                        returns_type: row.get(6)?,
                        hash: row.get(7)?,
                    })
                },
            )
            .optional()
            .map_err(Into::into)
    }

    pub fn file_record(&self, filepath: &str) -> Result<Option<FileRecord>> {
        self.connection
            .query_row(
                "
                SELECT filepath, phase_origin, is_writable, content_hash
                FROM file_ledger
                WHERE filepath = ?1
                ",
                [filepath],
                |row| {
                    Ok(FileRecord {
                        filepath: row.get(0)?,
                        phase_origin: row.get::<_, i64>(1)? as u32,
                        is_writable: row.get(2)?,
                        content_hash: row.get(3)?,
                    })
                },
            )
            .optional()
            .map_err(Into::into)
    }

    pub fn log_hallucination(
        &self,
        symbol_name: &str,
        phase: u32,
        model: &str,
        error_type: &str,
        message: &str,
        suggestion: Option<&str>,
    ) -> Result<()> {
        self.connection.execute(
            "
            INSERT INTO hallucination_log
              (symbol_name, phase, model, error_type, message, suggestion)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6)
            ",
            params![symbol_name, phase, model, error_type, message, suggestion],
        )?;
        Ok(())
    }

    pub fn record_transition(
        &self,
        from_phase: u32,
        to_phase: u32,
        files_frozen: i64,
        contracts_extracted: i64,
    ) -> Result<()> {
        self.connection.execute(
            "
            INSERT INTO phase_transitions
              (from_phase, to_phase, files_frozen, contracts_extracted)
            VALUES (?1, ?2, ?3, ?4)
            ",
            params![from_phase, to_phase, files_frozen, contracts_extracted],
        )?;
        Ok(())
    }

    pub fn stats(&self) -> Result<RegistryStats> {
        Ok(RegistryStats {
            contracts: self.count("contracts", "1=1")?,
            files: self.count("file_ledger", "1=1")?,
            frozen_files: self.count("file_ledger", "is_writable = 0")?,
            recent_hallucinations: self.count("hallucination_log", "resolved = 0")?,
        })
    }

    fn count(&self, table: &str, condition: &str) -> Result<i64> {
        let sql = format!("SELECT COUNT(*) FROM {table} WHERE {condition}");
        self.connection
            .query_row(&sql, [], |row| row.get(0))
            .map_err(Into::into)
    }
}

fn hex_hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
