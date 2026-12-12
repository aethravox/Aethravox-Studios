-- ============================================================
-- Migración 052: Renombrar tema Shadow Studios -> Nexa Studios
-- e intercambiar paletas Aethravox Studios <-> Nexa Studios.
--   - Quien usaba 'aethravox' (dorado/cian) pasa a 'nexa'.
--   - Quien usaba 'shadow' (morado/lila) pasa a 'aethravox'.
-- ============================================================

CREATE TABLE IF NOT EXISTS user_themes_new (
    user_id     INTEGER PRIMARY KEY,
    theme       TEXT NOT NULL DEFAULT 'aethravox'
                CHECK(theme IN ('aethravox', 'nexa', 'commoncents')),
    updated_at  DATETIME NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

INSERT INTO user_themes_new (user_id, theme, updated_at)
SELECT
    user_id,
    CASE theme
        WHEN 'aethravox' THEN 'nexa'
        WHEN 'shadow' THEN 'aethravox'
        WHEN 'nexa' THEN 'nexa'
        WHEN 'commoncents' THEN 'commoncents'
        ELSE 'aethravox'
    END,
    updated_at
FROM user_themes;

DROP TABLE user_themes;
ALTER TABLE user_themes_new RENAME TO user_themes;
