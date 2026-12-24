-- Synthetic coefficients for testing aggregation, independent of game data.
function GetSkillLevelData(setting, data, level)
    local v, p3 = string.match(data, "^(%-?%d+):(%-?%d+)$")
    if v then
        return string.format("%d,-1,%d", tonumber(v) * level, tonumber(p3))
    end
    return tonumber(data) * level
end
