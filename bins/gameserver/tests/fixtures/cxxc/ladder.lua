function pair()
    assert(ShowLadder(2, 4, 15) == nil)
end

function clamped()
    -- Matches Đường Môn script `ShowLadder(3, 7, 18)`: count > actual IDs.
    assert(ShowLadder(3, 7, 18) == nil)
end

function six()
    assert(ShowLadder(6, 2, 3, 7, 9, 18, 20) == nil)
end

function invalid()
    assert(ShowLadder() == nil)
    assert(ShowLadder(1) == nil)
    assert(ShowLadder(0, 1) == nil)
    assert(ShowLadder(-1, 1) == nil)
    assert(ShowLadder(2, 0, 26) == nil)
    assert(ShowLadder("invalid", 1) == nil)
end
