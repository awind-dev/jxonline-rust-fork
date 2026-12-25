function GetSkillLevelData(setting, data, level)
    if setting == "firedamage_v" then
        return tonumber(data) * level
    end
    return data
end
