-- Return NULL for unsafe paths so each caller can choose a local fallback.
SELECT CASE
    WHEN instr($path, char(0)) > 0 THEN NULL
    WHEN $path GLOB '*[' || char(1) || '-' || char(31) || char(127) || ']*' THEN NULL
    WHEN instr($path, char(92)) > 0 OR instr($path, '%') > 0 THEN NULL
    WHEN $path = '/' OR $path GLOB '/[^/]*' THEN $path
    WHEN $path GLOB './*' OR $path GLOB '../*' THEN $path
    WHEN $path GLOB '[A-Za-z0-9_]*' AND instr($path, ':') = 0 THEN $path
END AS path;
