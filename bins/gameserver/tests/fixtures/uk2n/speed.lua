function GetSkillLevelData(setting, data, level)
    if setting == "fastwalkrun_p" then
        return 66
    end
    local speed = {[1] = 12, [10] = 28, [20] = 46, [30] = 65}
    return speed[level]
end
