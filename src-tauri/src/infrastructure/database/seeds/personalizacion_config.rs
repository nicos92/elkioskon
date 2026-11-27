use rusqlite::Connection;

pub(crate) fn seed_personalizacion_config(conn: &Connection) -> Result<(), rusqlite::Error> {
    conn.execute(
        "INSERT OR IGNORE INTO personalizacion_config
         (id, nombre, logo_archivo, personalidad, updated_at, updated_by)
         VALUES (1, 'El Kioskon App', NULL, '', CURRENT_TIMESTAMP, NULL)",
        [],
    )?;

    Ok(())
}
