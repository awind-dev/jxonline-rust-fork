"""Snapshot số liệu ở bảng epic #100; chỉ dùng cho báo cáo, không dùng trong game."""

# Default tuple component is v1. ':1' = v2 (duration), ':2' = v3.
# Keys beginning with 'table.' / 'missile.' are raw table declarations.
EPIC = {
    85: {'physicsenhance_p':(30,51,75),'colddamage_v':(10,43,80),'seriesdamage_p':(1,5,10),
         'deadlystrike_p':(10,14,20),'skill_cost_v':(25,25,25),'skill_attackradius':(320,350,384),'missle_speed_v':(20,21,24)},
    80: {'colddamage_v':(15,138,275),'colddamage_v:2':(25,209,415),'seriesdamage_p':(1,5,10),
         'skill_cost_v':(10,10,10),'skill_attackradius':(320,350,384),'missle_speed_v':(20,21,24)},
    385:{'physicsenhance_p':(40,103,175),'colddamage_v':(10,62,120),'seriesdamage_p':(5,16,30),
         'deadlystrike_p':(10,19,30),'skill_cost_v':(20,20,20),'skill_attackradius':(384,414,448),'missle_speed_v':(24,25,28)},
    82: {'colddamage_v':(35,167,315),'colddamage_v:2':(45,236,450),'seriesdamage_p':(5,16,30),
         'skill_cost_v':(25,29,35),'skill_attackradius':(384,399,416)},
    88: {'physicsenhance_p':(80,224,385),'colddamage_v':(10,138,282),'seriesdamage_p':(10,28,50),
         'deadlystrike_p':(15,33,54),'skill_cost_v':(30,32,35),'skill_attackradius':(448,478,512),'missle_speed_v':(28,29,32)},
    91: {'colddamage_v':(70,409,787),'colddamage_v:2':(80,651,1287),'seriesdamage_p':(10,28,50),
         'skill_cost_v':(30,44,60),'table.AttackRadius':(400,)},
    328:{'physicsenhance_p':(10,67,237),'colddamage_v':(10,57,111),'seriesdamage_p':(20,20,60),
         'deadlystrike_p':(10,30,54),'skill_cost_v':(35,35,35),'skill_attackradius':(448,478,512),'missle_speed_v':(28,29,32)},
    380:{'colddamage_v':(20,232,770),'colddamage_v:2':(30,267,1000),'seriesdamage_p':(20,20,60),
         'skill_cost_v':(30,46,65),'table.AttackRadius':(400,)},
    243:{'colddamage_v':(35,167,315),'colddamage_v:2':(45,236,450),'seriesdamage_p':(5,16,30),
         'skill_cost_v':(25,29,35),'skill_attackradius':(384,399,416),'missile.Speed':(12,)},
    329:{'physicsenhance_p':(30,85,148),'seriesdamage_p':(20,38,60),'deadlystrike_p':(10,14,20),'table.AttackRadius':(400,)},
    331:{'colddamage_v':(10,204,420),'seriesdamage_p':(20,38,60),'missle_speed_v':(24,25,28),'table.AttackRadius':(400,)},
    77: {'addphysicsdamage_p':(15,109,215),'deadlystrikeenhance_p':(6,20,36)},
    79: {'addcoldmagic_v':(15,251,515)},
    252:{'addcoldmagic_v':(30,118,216,315),'addcolddamage_v':(70,146,230,315),
         'attackspeed_v':(12,28,46,65),'castspeed_v':(12,28,46,65),'coldenhance_p':(8,17,27,37)},
    93: {'lifereplenish_v':(275,500,750),'lifereplenish_v:1':(36,36,36),'skill_cost_v':(100,100,100)},
    86: {'fastwalkrun_p':(9,36,66),'fastwalkrun_p:1':(18,18,18)},
    89: {'lifereplenish_v':(1,7,15),'manareplenish_v':(1,5,10)},
    92: {'lifemax_p':(30,75,125),'lifemax_p:1':(144,144,144)},
    282:{'fasthitrecover_v':(1,10,20),'freezetimereduce_p':(1,14,30),
         'poisontimereduce_p':(1,14,30),'stuntimereduce_p':(1,14,30),'fatallystrikeres_p':(1,10,20)},
    332:{'lifereplenish_v':(1,7,15),'manareplenish_v':(1,5,10),'allres_p':(1,19,40)},
}

# Extra numbers called out in the epic: weapon gates, no AR, end-level synergies,
# and the two child auras' durations. Values for engine timing/shape are reported
# as declarations separately; this audit does not re-verify binary control flow.
for _sid in (85,80,385,82,88,91,328,380,243,329,331):
    EPIC[_sid]['table.EqtLimit']=(0 if _sid in (85,88,328,385) else -2,)
    EPIC[_sid]['table.IsUseAR']=(0,)
EPIC[206]={'fastwalkrun_p:1':(18,18,18)}
EPIC[207]={'lifereplenish_v:1':(18,18,18),'manareplenish_v:1':(18,18,18)}
SYNERGIES = ((80,380,75),(80,91,35),(82,331,76),(85,328,60),(85,88,35),(88,328,70),(385,329,49),(91,380,80))
