# Bloomfall: where things stand
- core.js rules/levels (tested by test/bot.js [runs] [from-to]) | game.js UI+loop | models.js, gardens.js, gl.js = 3D | art.js = 2D fallback and HUD icons | sound.js
- test/look.js out.jpg WxH "menu" "L3:fly" ... takes stills; test/shots.js plays the menus, touch, resume, win and loss.
- Round 1 (3D renderer, garden 5, mushrooms, Pim) done.
- Round 2-3 (bounce preview, shot meter, 12 trials, daily streak, title garden grows with flowers won) done. test/trials.js = trial difficulty, test/trialui.js = trial screens.
- Round 4-5 (layered music per garden that builds with the multiplier, 7 unlockable drops, bud entrance, flowering finale) done. test/music.js measures loudness.
- Round 6 (winter garden: frosted buds, burrows, Wren; hills rebuilt with even mesh) done.
- Round 7: test/soak.js 2d|3d plays every garden and trial to the end; 3D run clean, memory steady.
- Round 8: endless mode (test/endless.js), landscape title screen, cheaper shadows, Graphics full/light switch.
- Round 9: tide garden (bubble currents, Coco the crab), 21 levels in 7 gardens.
## Next
Round 10 done: balance (test/curve.js runs from-to), two extra drops after two losses in a row.
Ideas: real-phone tuning from player feedback (difficulty, speed, sound levels), more gardens, leaderboard (would need shared storage).

Round 11-14 (visual pass): lens.js = soft-focus scenery (garden drawn at half size, blurred, glow added; field drawn sharp on top; SPLIT in gl.js is the depth where they meet, per garden), edge light on every model, water/field/caustic shaders (`patch` in gardens.js), mist, groves, background life (`flutter`, `drift`, `fallingLeaves`, `shootingStar`, `rainRings`), unfolding petals, splashes, wobble near hits, blinking (`lids`). Shadows refresh every other frame. test/cost.js = draw cost per garden. The number of lights must stay constant or every shader rebuilds.
Round 15-17: garden pictures in the level list (img/, made by test/covers.js, rerun after changing a garden), fade between screens, win screen animation, gardeners fly to the green bud when their power fires (`powered`), gardens gain colour as coral buds wake (`wake` in lens.js). three.js treats only `visible === false` as hidden, so always give it a real boolean.
Round 18: each garden's three levels sit at a different time of day (`HOURS` in gl.js, `hourOf` in game.js).
Round 19: canyon garden (world 7, levels 21-23), Fenn the fox (Big drop: `b.big`, `b.r`), tumbleweeds (`b.cap` with a motion), warm air = `streams` drawn as dust. 24 levels in 8 gardens; menu flower spots 0-83.
Round 21-22: fewer triangles, `settle`/`store.pace` (detail level remembered), one-time tips (`tip`, `teach`, `store.tips`), ghost finger on the first shot, no dialog before the very first game, `ADVICE` after a loss. test/first.js films it, test/frame.js [garden] = frame cost.
Round 23: ten levels and trials 1 and 10 rebalanced (test/curve.js, test/trials.js: about 50-90% wins for the levels).
Round 24: glasshouse, orchard and winter furnished; `KIND.cream` is for scenery so no backdrop flower looks like a coral bud.
Round 25: `revive` rebuilds the 3D view after the phone takes it away (up to 4 times, resets after a quiet minute; test/lost.js), "Coral rings" option (`store.marks`).
Round 26 (asked for by a player): slow motion. `staging()` in game.js decides time speed, camera and spotlight: last drop leaving the bell, near coral buds, falling towards the snail; last coral bud (`willWake` plays the real rules ahead to know if it will hit). `hold.k` = spotlight strength, `headline` = big fixed words. Holding the screen skips the last-drop slow motion; reduced motion turns it all off. Particles: `sparks`/`puff()` in game.js, `free` meshes in gl.js, at most 420 (190 when struggling, 110 in light graphics). test/moment.js last|catch|bud|miss films it.
Round 27: each gardener's power has its own burst (`FLOURISH`), colours (`TINT`), lasting trail (`linger`) and phrase (`Sound.power`). Particles are painted, not added as light, so colours survive pale skies.
Round 28: surfaces painted from the model's own shape: `clay({ skin: 'fur'|'terra'|'gloss'|'damp'|'bell' })` in models.js; `dab` lays a round spot on an egg-shaped body; pods have leafy ends; open flowers have veins (`unfold` in gl.js). test/close.js out.jpg = close-ups of every model.
Round 29: `GROUND` (lawn, snow, desert) and `DAPPLE` (moving leaf light) in gardens.js, `swayMat(.., { leaf: true })` = veined leaves. Keep ground plants behind z = -44 or they poke through the snail's pot.
Round 30 (speed): the blurred scenery is redrawn every other frame while the camera rests (`reuse` in gl.js, `soft.finish(reuse)`), noise is a baked picture (`uN` in gardens.js), matte ground/grass/hills use the cheaper Lambert material (`matte`). test/gpu.js [folder] compares versions, test/heavy.js garden = what costs most. test/all.sh runs every check.
Round 31: level cards carry a map of the buds (`plan` in game.js), result cards show the gardener (`crown`, `portrait(el, i, 'glad'|'low')`). test/screens.js out.jpg = stills of menus and cards. Fixed: Odo's pad could appear over the prize pots.
Round 32: the firefly (`firefly`, `fireflyAt`, `glowing` in core.js; `M.firefly`, `bug` in gl.js) visits before drops 2, 5, 8... past the first garden and doubles that shot; not in trials. Skill shots (`skill` event): Side to side, Coral trio, Rim shot. look.js scenes `L5:bug`, `L8:ride`.
Round 33: field notes, `notes.js` (16 feats, `Notes.see` per event, saved in `store.notes`, `store.fresh` marks new ones), pop-up `#note` (`field`, `noteTick` in game.js), menu section `#notes`. Six and twelve notes open the Lantern and Aurora drops (`notes:` in Art.DROPS, which must stay at the end since `store.drop` is an index). Checks: `test/notes.js games`, `test/noteui.js out`.
Round 34: the cloud terrace (world 8, levels 24-26), Tilly the lamb (Rain shower: `rain`, `shower()` in core.js, `rainy` in gl.js), ferry clouds (`b.cloud(x, y, motion)`, `clouds`, a riding drop has `b.on`, each cloud carries a drop once per shot; `letGo()` on a tap or space; `M.ferry`). look.js scene `L26:cloud`. 27 levels, 9 gardens, 93 menu flowers. Adding a garden touches: WORLDS + GARDENERS (art.js), LOOK/col/BUILD (gardens.js), SPLIT/folk/power colours (gl.js), LIDS + gardener (models.js), SONG/TUNES/power (sound.js), TINT/FLOURISH (game.js), wildLevel, covers.js, test counts.
Menu switch `store.all` ("All levels open") opens every level and gardener; test/openui.js.
Round 35: six trials for the later gardens (t12-t17; goals `hops` and `rides`; menu flower spots 93-98), ferry clouds in about a third of Endless gardens.
Round 36: reactions. `posy` (gl.js) = a flower in the snail's pot per catch, up to seven; `reach`/`sulk` move its eyes, `gloom`/`snub` in game.js make the gardener droop after a miss and the snail sulk after a near miss. look.js scenes `L4:posy@7`, `L8:sad`, `L25:reach`.
Round 37: leftover drops go up as fireworks after a win (`salute`, `launch`, `rockets`, `owed` in game.js; not in Endless, where drops carry over); a tap skips them. look.js scene `L25:salute@170`.
Round 38: `letters()` in game.js draws the big words (win, last drop, saved, points multiplier) letter by letter. A stray portrait in the corner of test stills comes from stubbing `gl.render`; the real page repaints at once.
Round 39: title lettering (h1 split into two layers of letters by game.js).
Round 40: daily and endless gardens draw on 13 patterns (`motifs`), all nine gardens and each garden's own trick; `share` sets coral buds by density. Seeds 20261224 and 20261225 keep the old pattern. test/daily.js days; look.js scene `D20270107`.
Round 41: the snail's face is its own mesh (`userData.face`) and stays turned to the player while it walks round.
Round 42: the crystal cave (world 9, levels 27-29), Kiko the bat (Echo: `b.echo`, event `echo`), prisms (`b.prism`, `prisms`, event `split`; each splits a drop once, at most six drops at a time; `M.prism`, `gems`), `M.crystals`. 30 levels, 10 gardens, 108 flowers. look.js scene `L29:gem`.
Round 43: seven levels evened out (test/curve.js), trials t18-t19 for the cave (goal `splits`; flowers 108-109), 18 field notes.
Round 44: fine aim (hold still .45 s, `fine`/`still`/`steady()`, test/fine.js), moving aim line, coral left asleep snores on a loss (test/asleep.js). In tests step with tick(20), not many tick(1): each call draws a frame.
Round 45: the glasshouse repainted (blue sky, white frame, sage wall, cream tiles) in gardens.js; covers remade.
Round 46: the winter garden got a lit village, fence lanterns, lighter hills, a brighter aurora and a proper hut (gardens.js); covers remade.
Round 47: pond gets a footbridge, boat and swimming duck family; meadow gets turning windmills and hay bales (gardens.js); covers remade.
Round 48: an owl and fruit basket in the moon orchard, a sea turtle in the tide garden; covers remade.
Round 49: scenery reacts to play: `watch()` in gl.js passes {x,y,fly,joy,wind} to each garden update (owl, snowman, ducks, windmills, turtle). test/watch.js out.jpg level.
Round 50: `critter()` in gardens.js: hedgehog, meerkat, cloud rabbit, mole; `together` passes (t, s) on.
Round 52: My gardens: `mine.js` (code format, `add`, `erase`, `level`), editor in game.js (`editing`, `edit(slot)`, `board()`, `touch/pull/lift`), ids m0-m5, codes in `store.mine`. Tests: mine.js, editor.js, stuck.js (no shot may fly for ever; a straight shot onto a mushroom used to).
Round 53: editor fits small phones (`seat()` slides the board up) and wide screens (tools at the side), draws at full rate.
Round 54: canyon rocks sandier, steam train on a trestle; covers remade.
Round 56: horizon glow for golden hour and evening (`sky` in lens.js, DUSK/OPEN in gl.js), levels start less faded (wake .9).
Round 58: editor pieces `t` (tumbleweed) and `k` (cloud) that go to and fro (`reach`, `way`, `inWay` in mine.js); 8 tools in two rows.
Round 59: example garden `Mine.HEART`, offered while the shelf is empty.
Round 60: ribbon of light behind each drop (`tails` in gl.js, one strip per drop, own small shader, tinted by the drop skin); the old dot trail is 2D only.
Round 61: trials t20 'Wall to wall' (goal `banks`) and t21 'Hang time' (goal `air`, seconds), 20 field notes (`air`, `make`; `level.own` is false for the example garden), menu has 120 flower spots.
Round 62: glasshouse lawn has flowers and a wheelbarrow; `daisy()` in models.js is the cheap small flower (about 370 triangles, `plant` is 1,000+); world 0 blur line is -70; covers remade.
Round 63: moonflowers in the orchard, daisies on the cloud terrace (`daisy`). Covers remade.
Round 64: `rays` in gl.js fan out behind a gardener using their power; the power bud's score sits below it; big floating words (size 18+) move apart in `text()`.
Round 65: the last coral bud gets golden rays too (`crown`, `shine()` in gl.js).
Round 66: wall vines (`vines` in gl.js) hidden in the menu; held sideways, the pause button sits beyond the vine (`resize`).
Round 67: the drop wobbles after a bounce (`dews` in gl.js, `userData.hit`); its white ring fades as the camera zooms (`ringed` in game.js); 'Last drop!' sits lower (`headline.y`).
Round 68: `PICTURES` in core.js: eight whole-board drawings (`ink` walks a line). Daily: every third day, each in turn; endless: about one garden in three. test/pictures.js out.png draws and measures them.
Round 69: the end pot a drop lands in bounces and grows a flower (`game.potAt`, `pots` in gl.js).
Round 70: eleventh garden "The blossom court" (world 10, levels 31-33 on screen), Bao the panda, power Firecrackers (`b.bang` in core.js), `swing` motion with `cords` in gl.js. A new garden also needs: LOOK, leaf colours in `common`, BUILD, SPLIT, OPEN, LIDS, `folk`, TINT, FLOURISH, SONG/TUNES/power phrases, `spots`, covers.js, and the counts in test/soak.js (33 levels, 22 trials).
Round 71: trials t22 'Pull strings' (goal `strings`) and t23 'Loud and clear' (goal `booms`). test/total.js levels = triangles per garden (blossom court 205k, like the others).
Round 72: piece `s` in My gardens: five buds on a swinging string (`swept`, `touches`, DROP in mine.js); 9 tools, five to a row on phones, three when held sideways.
Round 73: blossom court level 33 is a real evening (sky tint, `hour` now passed to every garden's update), lanterns glow; darker stone lamp. Idea: use `hour` for lamps in other gardens (cabin windows, glasshouse bulbs).
Round 74: `evening()` in gardens.js: third level of worlds 0, 1, 7, 8, 10 (`EVE`) has a dark sky, thin haze and stars.
Round 75: evenings also have amber fireflies low over the grass (`flies` in `evening`), glowing bulbs in the glasshouse, faint light shafts, no rainbow; `night` in gardens.js is 1 on those levels.
Round 76: evening levels play the tune 13% slower with quiet crickets (`night` in sound.js, second argument of `Sound.world`).
Round 77: sky lanterns go up at a win on evening levels (`kites` in `evening`, `won` in gl.js `watch`); field notes 'Well strung' and 'Small thunder' (22 notes).
Round 78: orchard trees deep violet with pale gold fruit, so blue and coral buds stand out; cover remade.
Round 79 (asked for by a player): the pieces stand out. `veil` in gl.js is a dark plane behind the buds, inside the vines (`VEIL` = strength by hour, colour from the garden's `mid`); buds drawn 12% bigger (rules unchanged); crystals glow more. The Windows version has the same.
Round 80 (idea 1 of the ideas log): gifts in Endless. `GIFTS` and `offer(seed, n, have, gardener, ready)` in core.js (the same run always offers the same three), `new Game(level, g, seed, gifts)`; in game.js `giftRow`, `giftPick`, `giftCard` (left before choosing: `store.run.owed`), `carried`. Pot width is `game.potHalf`, moss is `net`. test/gifts.js out-folder. A new gift also needs a picture in `GIFT` (then node tools/icons.js web), `GIFTS` in src/game.rs in the same order, and new recorded games.
Round 81 (idea 2 of the ideas log): garden finales. `FINALES` and `finaleLevel(k)` in core.js, saved as `f0` to `f10`, opened by the garden's third level. Each borrows a level: either a gardener in a bramble cage (`who`) or Jinx the magpie on a path (`ax`, `ay`, `w`). The rules are `bossAt`, `bossUp`, `tally.boss`, events `boss` and `free`; the look is `cage()` and `magpie()` in models.js and `boss()` in gl.js, beads and the 2D version in `bossMarks`. A finale flower counts for nothing else (no totals, no title flowers). test/finales.js out-folder ids.
Round 82 (idea 3 of the ideas log): challenges. `dareCode(day, score)`, `readDare`, `dareLevel` in core.js; the level id is the 14-letter code itself (starts with `c`). Cards `dareSend`, `dareEntry` (under Today), `dareIntro`, `dareResult` in game.js. A challenge changes no records, flowers or streak. The daily garden no longer gives two extra drops after two losses, so scores compare. test/dare.js out-folder.
Round 83 (idea 8 of the ideas log): moving progress. carry.js packs flowers, scores, field notes and the best endless run into one line and merges it on the other side (the better score stays); src/carry.rs does the same. Not carried: own gardens, a garden left half-way, settings. A new level, trial, finale or note is picked up by itself at the end of its list. After changing carry.js run `node tools/carry.js web`. test/carry.js out-folder.
Round 84 (idea 6 of the ideas log): two players on one screen, from a level's card. Level id `d` + level; `duel.other` holds the garden of whoever waits, `duelResult` swaps the two after every drop (through `doneAt`) and shows the end card when both are done. Nothing is saved. test/duel.js out-folder.
Next ideas: level-map thumbnails in evening colours; phone feedback first (speed, sound, slow-motion length, difficulty, name).
