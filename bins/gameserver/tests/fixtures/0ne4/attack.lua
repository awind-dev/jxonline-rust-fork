function GetSkillLevelData(setting, data, level)
    if setting == "physicsdamage_v" then
        return tonumber(data) * level
    end
    return tonumber(data)
end
