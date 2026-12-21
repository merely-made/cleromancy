# Soothsayer: a fortune-teller and a community of regulars

**Status (2026-12-21): playable offline.** The booth uses the whole
performance, generated visitors, returns and a local Cosmograph community.
The word study and procedural biography reader remain separate.

A player chooses whom to read for and tailors a fortune to persuade or
delight that person. Language is the fabric (D59). How you put the words
together is part of what you have to say. A good encounter can bring
someone back. Who keeps coming, what they remember and what changes in
their lives give each player a different community. The daily puzzle
remains part of that practice.
Cleromancy's [atlas](2026-11-01_divination_mere_plan.md#o9-comparative-atlas-and-personal-practice)
is a reference for the player.

This is the design and decision record. The game's replacement plan
is `soothsayer/design_docs/2026-12-20_whole_reading_plan.md`. It covers
the editing and performance model, how a listener interprets a whole
reading, evidence, the saved practice and the checks across all forms.

## The original occasion (historical)

Source: `https://redditgameofday2026.devpost.com/rules`, read 2026-11-11.

- Submission period 2026-11-11 12:00 PT to 2026-12-08 18:00 PT. Winners around
  2026-12-17.
- Build a new daily game on Reddit's Developer Platform (Devvit Web,
  Interactive Posts). "Apps built around a bite-sized daily experience", "easy
  to get the hang of", with "a satisfying daily loop".
- Four equally weighted criteria: Delightful UX, Polish, Reddity, Daily Content.
  A first pass/fail stage checks that the project fits the theme.
- Submit: app listing link, `README.md` in the app root, a demo post in a public
  subreddit with fewer than 200 members, a text description; optionally a video
  under one minute and a public repository.
- Existing work is allowed if significantly updated in the window. Submissions
  stay the entrant's property, subject to Reddit's Developer Terms (not read).

## The game as ruled

- **Customer.** Three axes. The *planet* is the classical planet closest to
  the Moon in the real sky that day and sets which sounds the customer likes.
  The *sign* is the customer's own, from the daily seed, and sets what they
  came to ask about. The *element* is that of the sign the real Moon is in on
  the day, and sets their mood. "Mars x Water x Libra" is a Libra visiting
  under a water Moon that stands nearest Mars.
- **Reading.** The day sets the daily customer and featured spread. The player
  can choose another spread to change how they answer. They can shuffle the
  face-down deck repeatedly and commit their personal draw by revealing the
  first card. The player builds a hand of words to deliver to this person.
  Prosody is central. The player marks stress, phrase boundaries and
  pauses on the page and revises at leisure (D64). The released forms
  are templates, pairs and chains.
- **Consultation (D66–D67).** Learn which words and connections shape
  this person's world and tendencies. Different methods open different
  questions (D73). The visitor chooses what to tell you. Each trial
  aloud costs trust and is remembered even if cut. Probing a refusal
  or reversing advice without new evidence costs extra (D72).
- **Reaction (D47, D65).** The player can judge the draft's craft and
  relevance without having to read an expression. The customer responds
  to the reading in their own voice. Their concern, taste, delivery
  and chance shape the response. An odd fortune can delight a customer
  who enjoys how it was told. Mora measures sound and the association graph
  describes card connections. The breakdown follows delivery.
- **At the door (D49).** Choose between the shared daily, a walk-in and
  a returning face when available. Keep the archive separate. A player's
  regular is distinct from a walk-in nominated for a public weekly. Shared
  visits should stand alone.
- **Judgment (D63).** The game settles the reading's quality and value
  at delivery. Skill in the craft of words multiplies customer interest.
  Linguistic support determines the readings that count toward craft,
  independently of the listener's recognition (D71). Later recognition
  cannot change the score.
- **Regulars (D50–D51, D63, D75).** A useful thought or prized turn of
  phrase earns a return from an interested customer. Low trust constrains
  later disclosure rather than cancelling the return. After
  meeting again, the player can invite that person onto the roster.
  Jobs, possessions, promises and relationships can change. One person's
  choice can change another's prospects in a small connected community.
- **Advice (D52, D76).** Take a stance on a concrete possibility. Use the
  cards, words and delivery to make the case. Let the client decide at
  delivery if ready. After their departure, review the outcome separately
  from their reaction at the table and the judgment of the words.
- **Community and time (D53–D54, D68–D70).** Generate overlapping circles
  around places, projects and households, with room for outsiders. Real
  time sets visiting hours and the visiting sky. Missing someone's hours
  does not use up their story. Several consultations can share a day.
  The public daily keeps the real calendar. A sitting protects only its
  own live deadlines until the player delivers or ends it.
- **Accounts and writing (D55–D56).** People can misunderstand, keep
  confidences and pass on attributed gossip. Preserve what happened.
  Generate the situation and give it voice through reusable speech moves,
  vivid details and bespoke lines for especially meaningful moments.
- **Shared lives, separate worlds (D57–D58).** Cosmograph supplies the
  everyday-life generator. Each game supplies its setting and play. A
  fictional guest can be deliberately copied with selected history.

### Tailoring a fortune (2026-12-15)

In [Dressmaker](https://store.steampowered.com/app/4019220/Dressmaker/),
where you lay the pattern on the fabric shows in the finished garment.
The parallel for Soothsayer is that a listener can hear the particular
choices you made. The finished reading is something you composed.

**Reading, not ruled.** Take *promise* from The Lovers reversed and
*silence* from the King of Cups reversed. Both appear in the booth's
`web/tarot-deck.json`. Turn the connection around:

> A promise becomes silence.
>
> Silence becomes a promise.

For Nell, the first might mean that if she moves without telling her
customer, he'll find an empty shoe counter. The second might mean that
every day she says nothing about moving, he has more reason to expect
her there. Same words, same relation. One asks how she'll keep her word.
The other asks what she's already given her word to without knowing it.

Possible moves at the table:

- **Turn a phrase.** Keep the cards in place. Swap which find acts on
  the other. Show the resulting line and let the listener react to the
  change in meaning. A symmetric echo may sound just as apt either way.
- **Try the line aloud.** Move emphasis in “I promised I'd be *there*”
  and “I promised *I'd* be there.” Would a sign at the old counter do?
  Could somebody else hand over the boots? Stress can change which part
  of the promise is in doubt even when the meter fits both readings.
- **Let the client alter it.** Keep the delivered line beside the version
  the client brings back. Nell may remember “Silence is a promise.” Now
  you can pick up the word she changed. Did she mean it always was one,
  or did it become one while she waited?

The proposed Performance record below would need the spoken order of
the finds independent of draw order, the relation's two roles and the
emphasized span. Keep the exact wording alongside the sense and card
trail. A remembered version belongs to the listener's account, linked to
that passage. It cannot replace the original or establish what happened.

**Proposed checks.** With the hand, listener and situation fixed, change
one choice. Can the listener name the difference it made to the dilemma?
If they can't follow the image, let them say where they lost it. With
the line fixed, change the promise that was actually made: “I'll be
there” versus “The boots will be ready.” Substitution matters differently
in those two cases. A remembered variation should still lead back to the
verbatim reading after saving and reopening both visits.

### Playing a hand of words (2026-12-16)

The challenge changes character with the customer (D60). A fortune can
be finely timed, bear on a real decision and admit a second reading.
Those are three different achievements. The extra points for ambiguity
depend on the quality of the performance and the readings it can sustain.

**D64, delivery on the page.** The player's marks belong to the line,
not to the speed of the player's hands. Allow them to move a stress,
regroup words and place or remove a pause without having to keep time.
Preserve the delivered marks independently of the dictionary stress.

**Reading, not ruled.** Give the player two things to listen for: how
this person speaks and where they hesitate over their question. Let the
player hear their own line back, see its stresses and grouping, and try
other wordings against the same draw. Distinguish a good line from one
that bears on this person's question. Save the numbers for delivery.

**Information in a consultation (D65).** A reader can judge the words
on the page without knowing what the customer thinks. Show which words
address a disclosed choice, person or deadline. Distinguish that from
what the listener will recognize or accept. An expression may add
character, but it cannot be the only way to read the work.

**What the reader discovers (D66).** The flash fiction is one telling
of a life. A reader is trying to work out how this person connects
words, experiences and choices. Start from what they volunteer. A
method opens a line of questioning. The customer can decline, withhold,
misremember or surprise the reader. A chart or a card supplies a way
into the conversation, not proof of a private fact. Astrology and tarot
are examples, not a complete list or fixed categories of information.

**Reading, not ruled.** Nell can give the five o'clock deadline without
the About panel also giving away the boots. Discovering the promise is
only part of the work. Does she hear keeping her word as being there
in person, or as making sure the boots get back to their owner? The
same advice can free her to move or ask her to break her word. Judge
whether the language gives her a credible way forward against what
matters to her. The biography's wording is not an answer key.

**Trying a line aloud (D67).** Edit freely in private. Mark the deliberate
act of saying a phrase to the customer separately from playing it back
to yourself. The spoken version joins the relationship's history.
Cutting or rewriting it is not a retraction. The risk is social, not a
flat fee for each experiment. Final judgment stays at delivery (D63).

#### A shared language for the hand and the visit

WordNet offers candidate senses. The unit that can match one to one is
a **claim with roles filled in**. “You owe her a letter” and “She owes
you a letter” have the same vocabulary. The debtor changes. Build the
same representation from both sides:

| Record | Fields and source |
| --- | --- |
| Source image | Tradition, source and edition, draw or sky configuration, interpretation passage, suggested senses and roles. A tarot orientation and an astrological interpretation can supply images; neither establishes facts about the client. |
| Concern | Observer, event or alternative, actor, action, affected person or object, time, polarity, possibility or obligation, stake, known evidence and what can be disclosed. Resolve these from the visit before wording the question. |
| Spoken line | Ordered words, syllables, pronunciation variants, grouping and prominence, source trails, proposed sense bindings and which words supply each role. Keep dictionary stress distinct from emphasis in this performance. |
| Hearing | Perspective, exact passage, sense and role bindings, supporting visit evidence, inference or advice and the phrasing that permits it. Keep the player's intention separate. |

Use edition-qualified sense IDs and explicit links to reusable actions
such as setting a device or choosing when to act. A grammar of phrases
supplies roles, scope, negation and conditions. It can carry those choices
through composition instead of trying to reconstruct them from the final
string. A metaphor needs an intelligible mapping between roles. Walking
to a broad category in WordNet is evidence of an association with a card,
not evidence that a listener owes someone a letter.

#### What makes two readings count?

The Tower reversed already offers *repair* and *time*. Baxter, the clock
repairer, has found the part for his brother's clock. For years the hands
have pointed to three. He knows how to fix it and has been putting it off.

> The TIME | is YOURS | to SET.

| Meaning of *time* | What Baxter could hear | What licenses it |
| --- | --- | --- |
| Clock reading | I can move the hands past three. | The stopped dial and his ability to set it. |
| Suitable moment | I get to choose when I'm ready to wind it. | The part is available; he has been hesitating. |
| Prison term | I get to decide the length of a sentence. | Reject: nothing in the visit gives him that role or decision. |

The first changes a setting, the second reserves a decision. Baxter
could act on either without acting on the other. The word *yours* makes
a case for agency in both. That makes the second hearing worth something.
Two synonyms for the same conclusion would buy nothing.

Try replacing *time* with *clock*. The booth gives the two lines exactly
the same rhythm score. The second still tells Baxter he can set the clock,
but now it takes an extra invention to read *clock* as his choice of
moment. Ask the player to point to what carries that meaning. This is
the difference between a double meaning and a sympathetic listener
supplying a second thought of their own.

For each perspective, generate candidates from the whole utterance and
keep only those that fit its phrasing, bind the necessary roles, respect
what that person can know and change how a live stake or choice is
understood. Advice can propose a change; it needn't describe an event
that has already happened. Merge equivalent conclusions. Keep the two
paraphrases and where they diverge so the player can judge the call.
Write reactions from those results, rather than awarding the points
because an author supplied a delighted reply.

#### A score a player can reconstruct

**D63 replaces the additive scorecard.** Judge craft and interest when
the reading is delivered. The game's rules judge quality and value;
the customer is not a mouthpiece for those rules. Skill multiplies
interest. Showing great skill and leaving this person cold is possible.
So is provoking an interested objection. Later vocabulary growth is
a possible effect, not a ruling or a source of retroactive credit.

**Reading, not ruled.** Keep three kinds of evidence distinct: what
the performed line can support, what this listener recognizes and
what they choose to say. Available meanings can bear on craft and
recognized ones on interest. A customer may discuss several meanings,
withhold one or say nothing. Public explanations respect confidences.
The exact credit for an unrecognized meaning, qualification thresholds
and multiplier are not set. Possible evidence for the two axes:

- **Performance:** matched accent positions / requested accents, respected
  phrase boundaries / requested boundaries, and cadence at the close.
  Count intrusive stresses as well as missing ones. Show the troublesome
  syllable. Unknown pronunciation stays marked; dropping unscannable
  words must not turn a partial performance into a perfect one.
- **Bearing:** for each supported reading, count distinct interests it
  connects to the proposed action and reservations it answers. Show
  the words that did the work. Keep the path back to the draw separate.
- **Double meaning:** require a qualifying performance and two distinct
  supported conclusions. Repeating a concern, listing senses or
  imagining an incompatible delivery cannot
  increase it. A precise single reading can still meet the client's brief.

Hold Baxter's delivered line fixed. Compare recognizing both readings
and mentioning only one with recognizing only one. Then let him name
both on his return. The first contrast tests recognition separately
from disclosure. The last must not change the original judgment.

Change the *requirements*, not just the passing total. A listener who
wants a measured answer might attend to a recurring beat and a clear
ending. Another might listen for a break that turns a warning into a
choice. Their questions determine what the line has to address. Neither
needs to be a harder version of the other. Keep earned points reproducible;
surprise, delight, agreement, future action and wanting to return can
differ (D47, D50). A glorious piece of nonsense can still be memorable.

**Learning a client.** Save what they repeated, the words they changed,
the beat they picked up and what they volunteered about why. Let the
reader compare those moments across visits. A regular who keeps quoting
the second half of a line after a pause offers a clue about phrasing.
“I fixed it, but I haven't wound it” reveals which distinction mattered
to Baxter. Either clue can change the player's next hand without granting
a passive loyalty bonus.

**Proposed checks.** Hold the hand constant and change one constraint
at a time. A new cadence preference affects performance, a swapped debtor
affects bearing, and removing authority over the clock setting removes
that hearing. The prison sense and a duplicate paraphrase earn zero extra
points. A replay reproduces the explanation even if the reader inspected
a different link last. Test across all five forms. An undisclosed fact
cannot appear in the public explanation.

### Reading twelve words (2026-12-16, D61–D62)

**Landed separately from the booth.** See `soothsayer/README.md`,
“Explore twelve words”. The study reads the relations already present
in WordNet. It gives the player evidence to interpret, not a personality
score. The scorecard above concerns a delivered fortune. Applying it to
the client's seed words would answer a different question.

**Done when:** sample 100 sets of twelve distinct written forms from
the complete English WordNet. Show the directed relations behind each
pair, how reach changes with depth, what makes the sets different and
which paths depend on generic categories or changing senses. Compare
controls on the same draws. Keep failures and unconnected words visible.
Let a reader supply words, check meanings and follow alternative routes.
Separate the experimental analysis from gameplay and from biography.

**Why depth matters.** Near the surface, unrelated draws mostly look
empty. Far enough out, almost anything can reach almost anything else.
Between those extremes, different words connect at different depths
through different kinds of references. Keep the trail. A shared spelling
convention and a shared trade may both be two links away. The evidence
for a reading is what those links say, not the fact that there are two.

**Where the player comes in.** A word can lead into one scene in one
sense and out into another in a different sense. Those are two paths
worth seeing. Joining them as though the senses were identical invents
a fact. Treat the gap as an invitation to interpret, not a reason to
silently pick one meaning. The dictionary cannot decide which events
happened to the speaker.

**Reading, not ruled.** A visitor can be generated on demand. Give them
a stable identity, initial entries, a record of later additions and losses,
and references to episodes in which the words occurred. An epoch can be
read as a comparison of two states of the same person. Distinguish a word
newly important in their life from one the reader has only just discovered.
Keep the person's history, what they say and the player's conjectures
separate. A clue is a passage in context. A return can change what an
earlier clue means. The reader still chooses whom to see again (D49–D50).

A possible short life account could use the places, objects and acts
in the draw as its material. Preserve the distinction between a quoted
term, its dictionary references and any invented connective detail.
There is no rule of the form “two adjectives imply a third trait”.
Test that a single authored override can replace an individual detail
without regenerating a shared event or another person's memories.

**Localization.** Keep the edition, source word and synset, and the
interlingual index (ILI) where present. A target lexicon can look up a
concept, then check its local senses and links. Recheck ambiguity on the
actual wording. Syllables, prominence and pauses can share a representation;
the pronunciation, segmentation, meter and acceptable performance need
language-specific evidence. The English study does not establish
cross-language coverage. See [lexical gaps](https://aclanthology.org/2024.acl-long.372/).

### Procedural lives from the same draws (2026-12-16)

**Landed separately from the booth.** Generate first-person accounts
for the existing hundred
draws without a language model, a requested plot, a draw-specific rule
or manual selection of winners. Give the generator the entries, not the
draw number. Use the source relations to select material, general rules
to invent episodes and a small grammar to tell them.

**Done when:** all accounts can be read together and individually.
Expose the paths, selected meanings, invented circumstances and unused
words. Check determinism, changes to the evidence, and awkward results.
Distinguish structural checks from judgments of literary quality.

**Result.** The [hundred lives](archive_docs/receipts/2026-11-11_fortune_teller_plan_receipts.md#a-hundred-lives)
use the same input as the explorer. Two paths may meet at a shared
reference. An opposite along a path can put two accounts in conflict.
Two narrower categories that share a parent can become separate credits
merged in a catalogue. Those are choices by the writer, not additional
dictionary relations. The same spelling in a second sense is shown
separately. The reader can withhold the chosen pair and compare lives
without changing the seed.

**Reading, not ruled.** The trails can change the visitor's question.
The present English grammar makes a small, conspicuously work-centred
world. It uses only two to four entries as concrete material per life.
The other words can remain open for interpretation.
The writer does not decide what the story means to the visitor or how
to score an answer. A different account under changed evidence is an
alternative, not a change of epoch.

### Lives from whole draws (2026-12-16)

**Landed separately from the booth.** Compare the same hundred visitors with a writer that
selects compatible propositions across each whole hand. Retain shared
references, separate lexical evidence from invented bindings and let
changes to the people and circumstances supply the question. Keep the
first writer's outputs intact. Neither the draw number nor the original
account can participate in generating a history.

**Done when:** all 100 can be compared side by side. Account for every
word including unused ones, distinguish genuine paths from grammatical
compatibility and test the effect of withholding each entry without
rerolling the visitor. Report repeated forms and poor readings as well
as gains. This is separate from the booth and from Cosmograph simulation.

**Result.** See the [paired comparison](archive_docs/receipts/2026-11-11_fortune_teller_plan_receipts.md#whole-hand-comparison).
The new search considers all twelve. The number of entries contributing
to an account rose from 3.29 to 6.14 on average, but those on retained
shared paths rose only from 2.46 to 2.65. A category can license an
invented role without connecting that word to another in the dictionary.
Disabling shared references changed the selected propositions in 69
draws and the question text in 51. None used all twelve.

**Reading, not ruled.** Distinguish a shared reference, a workable
sentence and a reason one event matters to another. In 94 a verb connects
three words. The visitor's years of companionship are fiction. The fact
that several practices depend on that companionship makes the departure
matter. In 86 losing a language has a consequence even though the
selected words have no retained shared trail. The new accounts can also
read like unrelated notes. These are two ways of writing against the
same evidence, not a ruling that either replaces the other.

### Personal community (2026-12-13)

Choosing between animated visitors is a choice about the person, the
practice and the advice the player wants to give. The resulting histories
are part of a collection the player makes, owns and manages. Distinguish
readings for oneself, real friends and fictional clients.

#### How a person comes back

**Reading, not ruled.** A regular can remember a particular thing you
said. On a later visit they can quote it back with a different meaning.
Their next question comes from what happened in between. The collection
is playable because it gives the pair a vocabulary of their own.

Separate the things a seed currently bundles:

| Record | What persists or changes |
|---|---|
| Person | Local person ID, origin, sign, resolved appearance kit, voice, habitual gesture, priorities. Two Baxters can be strangers. |
| Life event | Event ID, actors, cause, before and after facts, witnesses. Project current jobs, ties, possessions and commitments from events. |
| Visit | Visit ID, person ID, situation edition, bound people and objects, known events, open alternatives, sky, featured spread, offer and opening as shown. |
| Performance | Visit ID, actual spread, sealed hand and edition, stance, ordered phrases, senses, card paths, links, stresses, phrase groups, pauses and any cited memory. |
| Judgment | Delivery, rule edition, craft and interest with separate reasons, value as judged then. |
| Response | What caught their attention, what they took away, the actual reply, and any reason to return. Their eventual action is a separate event. |
| Relationship | Reader and person IDs, visits, remembered passages with their source and interpretation, outstanding follow-ups and roster membership. |

**At the door.** Fill an empty return place with another walk-in.
The orb shows who, why today, what kind of reading they hope for and, if
known, where you left off. Vary dilemmas and preferred forms across the
offers. Choosing a person should tell you something about the puzzle
without showing the draw. Keep the archive reachable separately.

The daily's public opening stays playable without private history. A local
continuation can branch from that visit. Nomination concerns the public
premise, never a player's continuation. Revisiting the same delivered
reading opens its record rather than earning another return.

**Making someone recognizable.** Build one jointed, pixel-snapped figure
from compatible silhouettes, heads, hair, clothes, hands and carried
objects. Resolve attachment points and check clearance for the walk,
seat and reach poses. Give a person a cadence and a characteristic action
such as smoothing a sleeve. Layer gaze, posture and the timing of that
action over the common poses. A habitual fidget stopping midway through
a phrase can say more than a smile. Show the same cue in words and use
held poses with reduced motion. Reuse the figure in the queue, at the
table and in the roster. Change a prop when its owner parts with it.

Derive independent random streams for appearance, life, visit, hand and
response from stable IDs and domain labels. Store resolved choices and
content editions. Adding a hairstyle must not change a job or a draw.
The character keeps their sign; the visiting sky varies mood and sound
taste per D7. Personality influences what they value and how they express
it. A portrait part must not encode the winning answer.

**Giving someone a problem.** Find a choice in the visitor's life
([generating connected lives](#generating-connected-lives)). A situation
can require a job but cannot assign one to a returning person. If a premise
expires before selection for a reason in the story, refresh the offer
and explain the change. A visitor going off duty is not such a reason.

**Visiting hours and deadlines (D68–D70).** The door follows real time.
At the next opening the customer can still bring an unanswered question.
Neither the reader's absence nor the number or length of other readings
spends a personal story. Genuine events can still change what is possible.
Before seating the visitor distinguish an unavailable person, a live
choice and an opportunity that has actually closed.

Accepting a visit preserves its opening and sky. Keep the hand under
D43's first-reveal rule. Pause deadlines directly at stake in that reading,
including across a saved draft. Nell seated at 4:55 can still take advice
on her five o'clock call after five. The baker's market does not wait
for Nell. Delivering or explicitly ending releases the hold. A late
reading can affect trust or future decisions but cannot undo an outcome
already settled before the consultation. Ending a reading does not
erase what the customer heard aloud (D67).

**Making a case.** Give the player a way to point at a possibility and
urge it, warn against it or attach a condition. Let the words do the
persuading. "Lend it until Thursday" leaves a different opening from
"Keep it" even if both readings connect trust and doubt. Neither is a
solution key. Show the competing interests in what the visitor says and
does. The puzzle is finding a way through the actual hand to express a
position this particular listener can take seriously or enjoy.

Keep the first-reveal commitment (D43). Normalize each form into the
same performance record, keeping the selected senses and trails:

| Form | What the visitor hears |
|---|---|
| Single | One image qualifying the proposed action. |
| Advice | A situation, an action in response and a likely outcome. |
| Two paths | One reading per live alternative. Keep which path is which. |
| Pair | Two images with the player's chosen relation and direction. |
| Chain | Six ordered links. A later link can answer an earlier doubt. |

Give linked readings access to delivery too. During editing show what
drew attention; reserve the considered reply for delivery.

At delivery, evaluate the whole reading once:

1. Find which stated interests the selected senses address, in what roles,
   and whether their connections support or complicate the stance. Repeated
   mentions of one interest count as one piece of evidence. Inspecting a
   different link cannot change the result.
2. Independently find what was striking in the sound, construction and
   delivery for this listener. Missing pronunciation is unknown. An odd
   reading can engage them through the performance itself. An impressive
   scan is not proof of interest. Use seeded variation
   among supported reactions. Show the reasons afterward.
3. Keep the particular line or connection that landed, with the listener's
   interpretation. They can disagree, remember it and want another reading.
   Decide their action from their priorities, feasible alternatives and
   what persuaded them. A wonderful delivery cannot give away their key.

**Returning.** Give each visitor two ways to remember a reading:

- A **thought** connects a possibility to something at stake and addresses
  the reservation that makes it difficult. A condition can do that even
  on a single card. The listener should be able to say what changed in
  their thinking, including why they now feel sure they disagree.
- A **turn of phrase** suits a taste they have shown and does something
  distinctive with the hand: a rhythmic surprise, an unlikely connection
  they can follow, a familiar image turned inside out. A favourite delivery
  button by itself cannot do this.

Author each route as a recognizable pattern of evidence with a reply
that cites it. For instance, bind a reservation about losing access to
the condition "until Thursday" and a time sense, or match a taste for
rhythm against a Mora scan of the completed line with a well-placed pause.
Use the delivered record rather than trying to parse unrestricted prose.
Let the visitor pick up one or several matches. Either route can earn a
return where the customer is interested. Without interest the reading
still has a record, but does not earn a return (D63).

For a match, save the passage and what could bring them back: a result
to report, an objection, or an invitation to hear more in that style.
When the reason comes due, offer a fresh question. After meeting again,
let the reader invite them to stay. Keep a regular on the roster between
questions, even after an awkward reading. Let the reader call on them,
revisit their history or retire them. Time away should not erase a bond.

On a return, put the remembered phrase beside the new card words. The
reader can echo it, challenge it or give it a new ending. Link back to
the original hand and forward to the consequence. The advantage is a new
move grounded in shared experience; quoting an old success earns nothing
by itself. Store the resolved records as versioned JSON. Old encounter
saves stay intact; never infer kinship or merge people from a name match.

#### Generating connected lives

**D51, D53–D56; mechanics below are proposals.** Write what people can
do for one another and what they care about. Let the booth notice when
those things come into conflict. A consultation shows a choice still open
in someone's life. It need not have a corresponding scene in a script.

**Start with a past.** Give people ordinary pursuits that can succeed
without the reader. Someone wants to be known for their own work; someone
else likes being the person others turn to. Both might volunteer for the
same market. Give each a way to pursue that desire, a value that can get
in its way and a habit that shows up in speech or action. Put them in
overlapping households, workplaces and shared undertakings. Let some
meet the community for the first time at the booth.

Run the same actions used during play to establish a short history. Keep
the deeds. "Helped with the watering three times" can explain who knows
the plants, who feels indebted, why the neighbour expects to be asked and
why the gardener worries about taking advantage. A single friendship
score would lose all four distinctions. Affection, reliance, obligation
and confidence in someone's discretion can differ in each direction.
Keep ordinary successes too: someone can come back to share good news.

**What to author.** Author reusable rules and language in TOML. These
are proposed records, not shipped content:

| Unit | Fields and responsibility |
|---|---|
| Project | Participants, desired change, milestones, needs, opportunities, expiry and what happens if left alone. A household or club can outlast its current participants. |
| Action | Typed roles, distinctness and consent, required facts, time or goods claimed, effects on success or refusal, who can observe which parts. |
| Stake | Person, valued outcome, reason or formative event, what would satisfy or threaten it. Several people can value the same thing for different reasons. |
| Event | Bound action, cause, time, participants, guarded changes and observations. Record a promise separately from its fulfilment, release or breach. |
| Account | Speaker, claim about an event, source and audience. Keep an observation separate from what the observer thinks it meant. |
| Dilemma | Decider, triggering change, live alternatives, what each protects or risks, affected people, supporting events and what the decider can say. |
| Speech move | Intent, required known facts, phrase variants by voice, gesture and references to the facts it expresses. |

An action like **lend** requires authority, present custody, a willing
recipient and terms. Move custody, retain ownership and open a return
commitment. The key grants access; the record affords listening. Only
a thing with an access rule opens a door. A recipe can be copied without
losing possession; permission to sell it and credit for inventing it are
different facts. These distinctions belong to the objects and actions,
so each new character can use them.

**How facts acquire meaning.** Write interpretations against changes
and roles. For each affected person, ask which of their pursuits or
past deeds the change touches. Keep the evidence, including conflicting
interpretations. A valuable pattern works across otherwise unlike acts:

| Change | Grounding in this life | Possible meaning for that person |
|---|---|---|
| A request turns into a standing assignment | The helper used to choose each time | Being needed versus losing the freedom to decline |
| A private contribution becomes visible | Someone taught, financed or made part of it | Pride in what grew from it versus wanting credit |
| A thing changes hands or state | The person ties a memory to its present form | Making use of it versus keeping a connection intact |
| Someone arranges a substitute | A promise was made to a particular person | Practical relief versus missing the promised company |
| A favour can finally be returned | There is an earlier unreciprocated kindness | Gratitude versus a wish to stop keeping accounts |

These are reasons to consider, not universal reactions. If the helper
has been looking for steady work, the same standing assignment can be
the opportunity they wanted. Carry the chosen reason into the opening,
the listener's response and their later decision. A trait that changes
only an adjective has done too little.

**Coverage of the current cast.**

| Published premise | Reusable ingredients | Another person's possible stake |
|---|---|---|
| Bread in the window | Make, teach, book, display, credit | Someone who taught the technique wants to see it carried on. |
| Postcard | Lose touch, invite, travel, cover a shift | The person who offered cover has a reason to go too. |
| Record | Acquire, cherish, offer, sell, repair | The buyer meant it as a gift and now knows what the sale would cost the seller. |
| Garden key | Help, entrust access, inspect, return | The neighbour likes helping but fears becoming responsible for every absence. |
| Clock | Inherit, preserve, source a part, restore | Another relative remembers the stopped hands as part of the object. |
| Nell's lease | Promise, move, delegate, find someone | The customer collecting boots was counting on seeing Nell herself. |

The right column is invented to show what the rules support. Bind it
only when the history earns it. These are not six prescribed sequels.

**Finding a consultation.** When a fact changes, reconsider projects
that depend on that fact. Index by participant, item, place, commitment
and due occasion. People pursue their own goals, offer help, decline,
make plans and act. A request can create a choice for its recipient;
it cannot commit them. Resolve competing claims against the same state
and record a change once. Recheck preconditions when acting. A plan that
falls through becomes a fact the person can respond to.

For a live decision, compare the consequences of feasible alternatives
on a copy of the affected facts. Include waiting only when it has a
meaningful consequence. Keep an alternative when it protects something
another would give up, changes who bears a cost, or exposes a genuine
uncertainty. Save the shortest explanation the visitor could give for
the trade. A hard choice can be about pride, tenderness or belonging
even when every practical need could be met.

For a claimed knock-on effect, change just the proposed action and hold
unrelated choices fixed. Can the same promise still be kept another way?
If so, do not tell the player it must be broken. If asking a substitute
would itself cost someone something, identify that stake instead. Stop
at the next independent choice. The neighbour might refuse; the reader
cannot know the whole future from the gardener's opening.

The booth selects among the choices people can articulate. Prefer a
specific reason for coming now, a tie the reader can recognize, and a
different kind of choice from recent visits. Count repeats by the
underlying conflict, affected roles and possible effects, rather than
the words or props. Rotate who initiates things. A regular's return is
owed even if their problem resolved offstage: let them report the result
and bring a fresh question. Quiet lives need not be thrown into crisis
to fill the queue. A missed offer is not a rejected friendship.

Keep three operations separate in Soothsayer: advance lives by recording
actions, find offers by querying that history, and render a visit from
the chosen facts. Browsing the orb must not advance anyone's life.
Only an actual event can affect another character. The advice targets a
specific alternative and can change how the listener weighs a stated
cost, never silently supply resources, consent or another person's trust.

**Turning events into speech.** Pick the speaker's point first. Choose
a concrete remembered detail, state what changed, then voice the part
they cannot decide. A guarded speaker might name the object and trail
off; another quotes somebody. Supply a plain rendering of each supported
fact, reusable turns of speech and distinctive lines with stricter
conditions. Tie pronouns, ownership, chronology and gestures to the same
bindings. If a line has no support, drop it. Keep a speaker's knowledge
separate from the simulation's access to the reader's notebook.

For instance, both people know the neighbour has watered over the fence.
The gardener can say, "They already know which pot needs water before I
do." After the handover the neighbour might say, "I liked being asked."
That last line needs an established pleasure in helping and a new worry
that the favour is becoming a duty. The key changes hands once; its
meaning changes depending on who is sitting across the table.

**Checks.** Replay a community with the same inputs, then remove the
causal event. Dependent questions must change or disappear; unrelated
histories should survive. Remove a witness and check the dialogue.
Test a spare helper, an unavailable one and a promise already impossible
before the reading. Distinguish who owns, holds and may use an object.
Test pleasure without compliance, a solved concern before a promised
return, and two superficially different offers with the same dilemma.

#### Sharing everyday lives with Isocosm

**D57–D58, planned adoption.** The common design lives in
`isocosm/design_docs/2026-12-13_everyday_life_plan.md` (cases 1343–1352).
The booth supplies its culture, occupations, visible dilemmas and ways
of reading. Its community has its own clock. It does not require a
running tabletop session. The interface and tests below are proposals.

**D62, scope.** An individual can receive a distinctive value through
seeding, generation or an authored replacement. Aggregation is an
operation over entities; a lineage is one possible aggregate. Other
games can use individual histories alongside aggregates. Soothsayer needs
only the relevant shared subsystems for a small community. Generating
terrain, regions, polities, ecology or a population in advance is not a
prerequisite. The word study runs independently of the simulator.

**What a word can do here.** A visitor can speak of borrowing a key that
the gardener described as lending. Both accounts can point to the same
handover. A word trail can suggest trust; it cannot prove the gardener
trusted them. Show the local expression, the speaker’s interpretation and
an optional English gloss separately. Preserve the chosen sense by source
edition and stable sense ID rather than a browser index. When the visitor
returns, let a change of mind sit beside the earlier reading. Test that
seeing a person save money does not disclose the private aim of that act.

| Concern | What Cosmograph supplies | What the design still needs |
|---|---|---|
| Founding | `quickstart::Pack` can admit named people with crafts, places and tenancies. | Generate overlapping circles, pursuits, dependencies and a past. Keep the same action rules for backstory and play. |
| People | `denizen`, `household` and `place_readings` derive kin, ties, homes and work from the world. | Include chosen households and non-resident groups explicitly. Do not invent kinship from co-residence. |
| Relationships | `standing_in` folds direct deeds into directional trust and affinity with evidence. | Distinguish gratitude, reliance and discretion when a decision calls for them. A global popularity score cannot answer these questions. |
| Requests | `willing::weigh` can explain acceptance, refusal and counteroffer. Agreements can change and end. | Generalize beyond craft, danger, share and caution to ordinary promises, deadlines, substitutes and release. |
| Possessions and work | Item custody, stock ownership, project reservations and consent have concrete rules. | Distinguish possession, permission to use, authorship and sentimental attachment. A project to reconcile with a sibling is not a construction order. |
| Intentions | `goal_threads` connects adoption, participation, causes and endings. | Generate motives and recognize competing stakes. A record of pursuing a goal cannot choose it for someone. |
| Accounts | `Knowing` supports observations, claims, attributed reports and corrections. | Express richer readings of events and restrict who can repeat what to whom, including what bystanders and later reports can reveal. |
| Time and history | `Session` advances, saves, replays and forks a world. | The booth resolves real visiting hours and sky, keeps pending stories and holds only the accepted consultation's deadlines. Its public daily and archive remain independent. |

**A shared question, different games.** Ask what this person can do next,
why it matters and who could know. A proposed read-only result carries
the world revision, decider, observer, alternatives, requirements, affected
commitments, reasons this observer can know and references to the events
supporting them. Keep complete simulation facts out of a visitor's view.
Distinguish a possible consequence from another person's unmade choice.

For example, someone who has watered the garden can accept custody of a
key while declining responsibility for every absence. Isocosm can offer
the player an action to negotiate that distinction. Soothsayer can let
the visitor ask how to draw the line. Both need the same reasoning about
access, duty and refusal. Only Soothsayer needs to decide whether a
particular turn of phrase about the key earns a return.

**Boundary.** Reading an offer or trying out advice is a query. A real
request, answer or handover is an action. Check the revision and live
conditions before recording it. The visitor can take advice into account
without treating it as their action. Run a single history per world.
Keep the reader's private language, roster, hand, delivery and invitation
in the booth. Give the world only the fictional facts its actors could
actually observe or hear. A friend's reading cannot seed an NPC's past.

Test the same history through both consumers: browsing leaves it unchanged;
after a handover, the same person holds the key, the same promise is
outstanding and the same observer can repeat the same account. Replaying
the performance must not transfer the key again. A corrected belief can
leave an earlier hearer mistaken. A confidence must survive direct report,
bulk telling and discovery through a place. The card game need not ship
the tabletop host. Whether the current Rust crate fits the booth's WebAssembly
build or needs a smaller shared library is unmeasured.

**Done when:** Soothsayer can obtain an offer from a Cosmograph person's
own competing purposes, show only what that person can disclose, record
advice without choosing for them, then reopen their actual response and
see what they did. A deliberate guest copy carries the selected fictional
history, can take a different path and never changes its source world.
Test that omitting a confidant also removes identifying references from
the copied account. Personal readings and friends are outside this path.

#### Personal records and Cleromancy

Only fictional clients take part in simulated responses and return rules.
Keep personal and friend readings out of generation, scoring and public
offers. The atlas can explain a reading through a named tradition; the
visitor responds in their own terms. How readers move their own records
between the applications remains open.

The [reading table](archive_docs/2026-12-13/2026-12-11_reading_table_plan.md)
offers reusable layout data. Sharing a layout or generating booth faces
from the same paths is a proposal. Soothsayer retains its voxel direction.

**Done when:** players can distinguish prospective visitors by person and
kind of reading, choose one, give a performance that affects a return, and
recognize the same animated regular with a changed concern. A prior reading
can be revisited beside its consequences without regenerating it. A changed
occupation has a history. Players can manage their collections, distinguish
their own, friends' and customers' readings, and still play the daily.

**Checks for this proposal.** Hold a hand fixed and vary the advice,
then hold the advice fixed and vary the telling. Show a persuasive reading,
a memorable miss and a pleasant but forgettable one. Repeat with the chain
focused on each link. Verify that reload cannot duplicate an invitation,
a transferred object leaves the giver's current portrait, a witness can
follow up and a stranger cannot quote a private reading. Reopen the
original after a content change and check that the portrait, hand, words,
voice and reply survive.

### Three game gates (2026-11-16)

1. **Generated customers.** A player can ask for a walk-in immediately.
   The generator combines a character and situation, including a reason
   for coming now. A recorded seed and generator version identify a visit.
   Favorite walk-ins can be nominated and promoted to weeklies. Retain a
   promoted character's identity and give return visits distinct scenarios.
2. **Generated semantic connections.** Interpretations supply starting
   ideas. The player follows an interactive graph from those ideas to words
   and phrases. Card connections remain explainable without prescribing
   the content or message of the fortune.
3. **Generated character reactions (refined by D65).** Check that players
   can assess craft and relevance even with the portrait hidden.
   The delivered reaction combines the situation, a character's taste and
   voice, the reading, and variation from a recorded seed. A coherent
   response to the predicament and a delightful bit of nonsense can both
   work for the same customer.

## Phases

**Current gameplay acceptance (2026-12-20).** F0–F3 describe the earlier
booth and distribution targets. F1's two scores and a pleasing reply
are insufficient for D47–D70. Use the whole-reading plan for gameplay:
the selected sense, the direction of an argument, the performance and
the listener's situation must survive delivery and later recollection.
The daily remains one offer among the three under D49.

### F0. Feasibility and shape

Done when:

- Devvit Web's client and server limits are read from a primary source and
  recorded in Findings: whether a webview can load WebAssembly, bundle and
  asset size limits, server runtime, storage, scheduling of a daily post.
- A WebAssembly module loads and runs inside a Devvit playtest post (D9). If
  it cannot, the fallback in D9 is taken and recorded.
- The seeded shuffle and draw live in a dependency-light crate inside
  Cleromancy (D11) that compile-checks for `wasm32-unknown-unknown`, the
  application uses it, and `tests/derived_selection.rs` still passes.
- `repos/soothsayer` exists (D10, D12).
- Reddit's Developer Terms are read and anything that bears on ownership or
  licensing is in Findings.

### F1. One customer, scored

Done when:

- The same date gives the same customer profile and featured spread on a
  second independent run. Each player draws their own hand, which retains
  its cards and orientations when the player returns to the reading.
- A filled template is scored on both axes, and a test shows a reading that
  suits the customer's taste outscoring one that does not, for at least one
  customer per planet.
- Every word in the bank has a pronunciation from a source whose licence is
  recorded.

### F2. The booth

Done when:

- A player can meet the daily customer, see the draw, fill the fortune and get
  the customer's reaction inside a Reddit post.
- The next customer is the previous day's daily, and so on back to the first
  day the game ran.
- A screenshot of the whole booth at phone width is in the receipts file.

### F3. Reddit-native and polish (original competition targets)

Done when:

- A new daily post appears without manual action.
- A player can share their reading where other players see it.
- The submission checklist in the original occasion is historical.

## Open questions

Each is Mark's to rule.

- How to recognize advantageous guidance amid conflicting interests.
- How to calibrate the numerical weights of craft, qualified ambiguity,
  interest and trial strain under D63 and D71–D73.
- How the player shapes the spoken line beyond the marks in D64,
  and which alterations the listener can offer in return.
- Which parts of a fictional guest's history the player may select and
  how the preview shows omissions.
- Which patterns of evidence let a listener remember a reading and what
  they can infer from it.
- What players can keep, annotate, export and carry between the two
  applications, and how readings involving real people are kept distinct.
- Which day boundary sets the customer and the Moon's sign (UTC, as
  `sky-timeline` uses, or something else).
- What the positions of the two-, four- and five-card spreads are called.
- When the Moon itself is the customer's planet under D21 (for example when
  no planet is within some distance of it), and what "closest" measures
  (ecliptic longitude or angular separation).
- Which sky events count for D19, what spread each brings, and whether a
  special replaces or joins the day's featured spread.
- How the 78 card faces of D20 are made, and what a reversed card looks like
  at about 100 px wide.
- What the game calls the deck (see Findings on the "Rider-Waite" name).
- Which guesser fills D34's words, and how a guessed word is shown.
- What a card's own associations are (the roots D27 measures distance from),
  for 78 cards upright and reversed, and who writes them.
- Whether card backs show definitions, which the measured 1.6 MB leaves out.
- The LibriSpeech lexicon's "public domain" listing is the page's word; no
  licence file was read.
- Where card tags come from: existing deck content, or newly authored.
- What the seven planetary tastes are, sound by sound, and what each element
  does to mood.
- Whether the sign's topic changes the word bank, the template, or only the
  weighting of card tags.
- Whether Reddit features beyond comments (flair, streaks, snoovatars) are in
  scope.

## Decisions

Initial rulings were recorded on 2026-11-11. Later rulings follow in order.

- **fortune_teller D1.** Which core to pursue. "1 seems doable, 2+3 (relating
  those two seems the core of any puzzle), and 3 (a lil blank canvas is not bad
  for a new target, no?)… i might even think like, what if you had to explain a
  tarot reading to someone, and your words were (generated) templated like
  madlibs but evaluated by mora against the customer's profile, drawn from the
  sky today. I'm maybe thinking of something like a cozy fortune teller
  simulator game…" Outcome: new.
  Links: area game · summary cozy fortune-teller: templated reading, scored by Mora against a sky-drawn customer
- **fortune_teller D2.** What the customer judges. "Sound plus card tags".
  Outcome: new.
  Links: area game · draws on fortune_teller D1 · summary two axes: Mora sound score, card-tag fit
- **fortune_teller D3.** The daily unit. "First customer of the day is the
  daily. Each subsequent customer is the previous day's daily". Outcome: new.
  Links: area game · summary today's daily first, then the archive backwards
- **fortune_teller D4.** How central meter is. "One taste among several".
  Outcome: new.
  Links: area game · draws on fortune_teller D2 · summary meter is one customer taste, graded
- **fortune_teller D5.** Base profiles. "Seven by planet for matching the week.
  Then we should apply the other two criteria as axes of variance like Mars x
  Water x Libra". Outcome: new.
  Links: area game · summary seven planets by weekday, crossed with element and sign
- **fortune_teller D6.** Where each axis comes from. "Element from today's
  Moon": planet from the day of the week, sign from the daily seed, element
  from the sign the real Moon is in. Outcome: refines D5.
  Links: area game · amends fortune_teller D5 · summary planet=weekday, sign=seed, element=Moon's sign
- **fortune_teller D7.** What each axis controls. "Planet=sound, sign=topic,
  element=mood". Outcome: new.
  Links: area game · draws on fortune_teller D5 · summary planet sets sound taste, sign the topic, element the mood
- **fortune_teller D8.** Where the design is written. "Inside
  cleromancy/design_docs". Outcome: new.
  Links: area docs · summary this plan lives in Cleromancy's design docs

- **fortune_teller D9.** Build shape. "Let's try 2 with a fallback of 1. No
  reason why 2 shouldn't work in principle, right?" Option 2 was Mora, Turquet
  and the seeded draw all compiled to WebAssembly and computing each day live;
  option 1 was Mora in WebAssembly with each day's customer and cards
  precomputed natively to a JSON table. Outcome: new.
  Links: area build · summary everything in wasm live; fall back to Mora in wasm plus a precomputed day table
- **fortune_teller D10.** Where the code lives. "New repo under repos/". The
  plan stays here (D8). Outcome: new.
  Links: area build · draws on fortune_teller D8 · summary the game's code gets its own repo under repos/
- **fortune_teller D11.** How the game reaches the seeded draw. "Cut a small
  draw crate": lift the seeded shuffle and draw into a dependency-light crate
  inside Cleromancy that the app and the game both use. Outcome: new.
  Links: area build · draws on fortune_teller D9 · summary one shared draw crate, cut out of Cleromancy
- **fortune_teller D12.** Working name of the game's repository. "soothsayer".
  Outcome: new.
  Links: area build · draws on fortune_teller D10 · summary the repo is repos/soothsayer
- **fortune_teller D13.** The kind of draw. "Single card, past present future,
  situation action outcome, three options, celtic cross… seems if the word
  banks come from the cards, then more cards means a bigger, more complex
  response. Could be difficulty!" Outcome: new.
  Links: area game · draws on fortune_teller D2 · summary spread size is the difficulty
- **fortune_teller D14.** What decides the spread. "We need two more then…
  seven spreads? Plus, big jump between 3 and celtic. Surely we could do 1, 2,
  3, 4, 5 card spreads? If not, 2 is a better fit, in terms of diff cadence
  (1, 3, celtic)". The weekly ramp was the option answered; "2" was the Moon's
  element deciding. Then, on the ladder: "1, 2, 3, 3, 3, 4, 5", Monday easiest
  to Sunday hardest: single card; a two-card pair; past/present/future,
  situation/action/outcome and three options midweek; four and five cards at
  the weekend. Outcome: new.
  Links: area game · draws on fortune_teller D13 · summary weekly ramp of seven spreads: 1, 2, 3, 3, 3, 4, 5 cards
- **fortune_teller D15.** Spreads in the hackathon cut. "One and three now,
  cross later", answered before D14's ladder; the ladder keeps the Celtic
  cross out and adds the two-, four- and five-card spreads. Outcome: refined
  by D14.
  Links: area game · draws on fortune_teller D14 · summary Celtic cross is after the hackathon cut
- **fortune_teller D16.** The deck. "Rider waite seems standard." Outcome: new.
  Links: area game · summary the deck is Rider-Waite-Smith
- **fortune_teller D17.** Reversals. "Reversals are in." Outcome: new.
  Links: area game · summary cards can come reversed
- **fortune_teller D18.** The ramp's first day. "Monday is the first day of the
  week." Outcome: applies D14.
  Links: area game · draws on fortune_teller D14 · summary the weekly ramp starts on Monday
- **fortune_teller D19.** Occasional extra spreads. "include extra spreads
  occasionally", triggered by "Sky events": a full Moon, eclipse, solstice or
  similar brings a special customer with a special spread. Outcome: new.
  Links: area game · draws on fortune_teller D14 · summary real sky events bring special spreads
- **fortune_teller D20.** Card pictures. "New art in the game's own style".
  Outcome: new.
  Links: area art · draws on fortune_teller D16 · summary original card faces, not scans
- **fortune_teller D21.** Taste and difficulty. "It would be nice if we could
  carry taste and difficulty", then "Vary them independently", then "Planet
  from the real sky": the weekday keeps the spread ramp, and the customer's
  planet is the classical planet closest to the Moon in the sky that day.
  Outcome: contradicts D5 and D6 on the planet's source; put back and ruled.
  Links: area game · amends fortune_teller D5 · amends fortune_teller D6 · summary planet = classical planet nearest the Moon; weekday keeps the ramp
- **fortune_teller D22.** Art style and how the faces are made. "Microvoxel,
  pseudo pixel style", made as "Voxel kit, majors bespoke": minors and courts
  are assembled from a small set of voxel pieces by data, and the 22 majors
  are hand-built scenes. Outcome: refines D20.
  Links: area art · draws on fortune_teller D20 · summary microvoxel pseudo-pixel; a voxel kit for minors and courts, bespoke majors
- **fortune_teller D23.** Rendering. "Real voxels, pixel-snapped": small voxel
  models rendered at low resolution with hard pixels, able to tilt, flip and
  turn over. Outcome: new.
  Links: area art · draws on fortune_teller D22 · summary cards are live 3D voxel models, pixel-snapped
- **fortune_teller D24.** The opening of a session. "Lil pixelesque generated
  customer walks in to the table, you look at the orb and it expands to show
  customer and circumstantial detail. Then the first spread is the daily, you
  get a random draw on the spread, and you have to describe it/their fortune
  pleasingly." Outcome: new. Read with D3: the draw is the day's seeded draw,
  the same for every player; Mark has not said otherwise.
  Links: area game · draws on fortune_teller D3 · summary customer walks in; the orb shows who they are; then the daily spread
- **fortune_teller D25.** Composing the reading. "Ui for that looks like
  flipping a card in the spread to see its word associations on the back,
  which you can click to open up a related word graph from the wordnet
  dictionary, right? You get the skeleton of the response from the customer's
  concern and you have to figure out what to say. The benchmarks your response
  would be judged by can allow us to offer a lil guidance, maybe". Outcome:
  refines D1 and D2.
  Links: area game · draws on fortune_teller D1 · draws on fortune_teller D2 · summary flip a card for its words; open a WordNet graph from any word; the concern gives the skeleton; scoring can guide
- **fortune_teller D26.** How words enter the fortune. "I'm ok with 1 but why
  limit wordnet? Why a subset? And there's likely pronunciation data
  available… seems like we're foreclosing covering more words!" Option 1 was
  picking words by walking the graph outward from a card's associations. The
  graph is the whole of WordNet, not a subset. Outcome: new.
  Links: area game · draws on fortune_teller D25 · summary words are picked from the full WordNet graph, not a subset
- **fortune_teller D27.** Card fit. "Graph distance": a word scores by how few
  steps it is from the card's own associations. Outcome: refines D2.
  Links: area game · amends fortune_teller D2 · summary card fit is graph distance from the card's words
- **fortune_teller D28.** Guidance. "Only after delivery": nothing while
  composing; a breakdown once the fortune is handed over. Outcome: refines
  D25.
  Links: area game · draws on fortune_teller D25 · summary no hints while composing; breakdown after delivery
- **fortune_teller D29.** Where the word graph lives. "Measure first": compact
  the full WordNet, measure its size and CMUdict's coverage of it, then
  choose between the client and the app's server. Outcome: new.
  Links: area build · draws on fortune_teller D26 · summary graph home decided after measuring
- **fortune_teller D30.** Words CMUdict cannot pronounce. "Add a second
  source, then a fallback": further open pronunciation data, phrases
  pronounced word by word, then a rule-based guess marked as a guess.
  Outcome: new.
  Links: area build · draws on fortune_teller D26 · summary widen pronunciation coverage; guess the rest, marked
- **fortune_teller D31.** Where the word graph lives, after measuring. "In the
  client": about 2 MB gzipped downloads with the game. Outcome: applies D29.
  Links: area build · draws on fortune_teller D29 · summary the full graph and pronunciations ship in the client
- **fortune_teller D32.** Finding the second pronunciation source. "Survey
  open sources first": check licences and measure how much of the gap each
  closes, then bring the numbers back. Outcome: applies D30.
  Links: area build · draws on fortune_teller D30 · summary survey open pronunciation data before choosing
- **fortune_teller D33.** The second pronunciation source. "LibriSpeech
  lexicon": listed public domain, joined to CMUdict. Outcome: applies D30.
  Links: area build · draws on fortune_teller D32 · summary CMUdict plus the LibriSpeech lexicon
- **fortune_teller D34.** Words no source pronounces. "Guess them, marked": a
  spelling-to-sound guesser fills the rest at build time and the game marks
  those words as guessed. No share-alike data ships. Outcome: applies D30.
  Links: area build · draws on fortune_teller D30 · summary remaining words get a build-time guess, shown as guessed
- **fortune_teller D35.** Entering the build. "This coverage, knot could also
  have :D nice, improving the stack through new development, pretty cool! I'm
  down for the action!" Outcome: new.
  Links: area build · summary go-ahead to build; stack improvements are welcome
- **fortune_teller D36.** Where the combined pronunciation source is built.
  "In Knot, Soothsayer consumes it": Knot's pronunciation provider grows to
  carry both dictionaries and the marked guesses, and the game pins it.
  Outcome: applies D33 and D34.
  Links: area build · draws on fortune_teller D33 · draws on fortune_teller D34 · summary the wider lexicon is built in knot-editor and consumed by the game
- **fortune_teller D37.** The draw crate's name. "Keep cleromancy-draw".
  Outcome: applies D11.
  Links: area build · draws on fortune_teller D11 · summary the shared draw crate is cleromancy-draw
- **fortune_teller D38.** LibriSpeech after the overlap finding. "Hmm. Could
  we do better guesses? Measure wiktionary, too". Outcome: reopens D33; the
  second source is not settled until guessers are compared.
  Links: area build · amends fortune_teller D33 · summary LibriSpeech's entries are guesses; look for better ones
- **fortune_teller D39.** Where guessing happens. "Both, table first": a
  precomputed table for the hackathon, then a guesser in the stack that
  replaces it when it measures at least as well. Outcome: refines D34.
  Links: area build · amends fortune_teller D34 · summary precomputed guess table now, in-stack guesser after
- **fortune_teller D40.** Finding a better guesser. "If there's a rust guesser
  (unless the prior art is also crosslanguage), trial. If not, let's do our
  own". Read as: trial an existing Rust guesser, or cross-language prior art
  in any language; with neither, write our own. Outcome: new.
  Links: area build · draws on fortune_teller D38 · summary trial Rust or cross-language guessers; otherwise build one
- **fortune_teller D41.** Wiktionary's role. "Yardstick only": used to measure
  and choose guessers; nothing derived from it ships. Outcome: settles the
  share-alike question left open on 2026-11-11.
  Links: area build · draws on fortune_teller D32 · summary Wiktionary measures guessers and is not shipped

- **fortune_teller D42.** Featured and selectable spreads (2026-11-15).
  One spread is featured for the daily customer. Players may choose a
  different form of response. Difficulty depends on the pairing of customer
  and spread, and card count alone does not determine it. Outcome: supersedes
  the fixed weekday ladder in D14, D18 and D21.
  Links: area game · amends fortune_teller D14 · amends fortune_teller D18 · amends fortune_teller D21 · summary one featured spread with selectable alternatives
- **fortune_teller D43.** Personal draws and the shuffle ritual (2026-11-15).
  Each Shuffle makes another randomized pass before any card is revealed.
  Revealing the first card commits that player's hand. The customer can lapse
  into increasingly impatient dialogue after repeated shuffles. Outcome:
  replaces the shared daily draw described in D24.
  Links: area game · amends fortune_teller D24 · summary repeated face-down shuffles and a personal hand committed on first reveal
- **fortune_teller D44.** New customers and return visits (2026-11-15).
  The authoring ledger records a customer's identity and voice, plus the
  concern, reason for coming today, featured spread and dialogue for each
  visit. Most visits introduce someone new. Occasional return visits contain
  enough context to play on their own. Outcome: new.
  Links: area game · draws on fortune_teller D3 · summary customer ledger with occasional self-contained return visits

- **fortune_teller D45.** Walk-ins and weeklies (2026-11-16).
  Add a procedural walk-in generator for repeat play. Players can upvote
  walk-ins for promotion to weeklies. A returning client has a new scenario.
  Outcome: extends D44.
  Links: area game · amends fortune_teller D44 · summary generate immediate visits and promote audience favorites
- **fortune_teller D46.** Interpretations as prompts (2026-11-16).
  Generate semantic connections from card meanings to words and phrases.
  The player takes suggestions from a graphical, interactive display and
  can improvise freely. Outcome: refines D25 and D27.
  Links: area game · amends fortune_teller D25 · amends fortune_teller D27 · summary turn meanings into explorable suggestions
- **fortune_teller D47.** Character reaction over correctness (2026-11-16).
  The fortune teller is a well-meaning fraud. Let the client respond to the
  situation, the player's words and delivery, and chance. Animate the client
  during composition. Even nonsense can land when the delivery feels
  mystical. Outcome: reframes D2 and allows in-progress character cues under
  D28. Numeric breakdown stays after delivery.
  Links: area game · amends fortune_teller D2 · amends fortune_teller D28 · summary animated reactions before and after delivery

- **D48, personal community and performance.** (2026-12-13)
  Simulator and character narrative: "A+C, though i do like the daily puzzle
  aspect of it too!" Mark wants to "pick a little procedurally
  generated/animated character, who if you play well becomes a regular and
  sticks around", a "tamagotchi collected community x persuasion performance
  puzzle loop" and "data that you own, make, manage as a personal joy."
  Distinguish “your own personal readings and the readings of your roster
  of irl friends and ‘customers’” and let the player pick "the sort of
  fortune telling you'd like to do/advice you'd like to give/who you'd like
  to be a regular." Outcome: refines D44, D45 and D47.

  Links: area game · draws on fortune-teller D3 · amends fortune-teller D44 · amends fortune-teller D45 · amends fortune-teller D47 · summary choose visitors and cultivate a personal community through readings, alongside the daily puzzle

Mark on the following four choices: "i like all four recommendations!"

- **D49, three offers.** (2026-12-13)
  "Three offers: the daily, a walk-in and a returning face when available.
  Keep the archive separate." Outcome: refines D48 and replaces D3's
  compulsory daily-first order. The daily remains a shared occasion.

  Links: area game · amends fortune-teller D48 · replaces fortune-teller D3 · amends fortune-teller D24 · summary choose among three offers with the archive separate

- **D50, an earned return and a chosen regular.** (2026-12-13)
  "A memorable performance earns a return; after meeting again, you can
  invite them to stay on the roster." Outcome: refines D48. Earning a
  return and inviting a regular are separate.

  Links: area game · amends fortune-teller D48 · draws on fortune-teller D47 · summary a memorable visit earns a return and a second meeting opens an invitation

- **D51, connected lives.** (2026-12-13)
  "A small connected community: jobs, possessions, promises and
  relationships change, and one person’s choice can affect another."
  Outcome: refines D48.

  Links: area game · amends fortune-teller D48 · draws on fortune-teller D44 · summary choices can change other lives through jobs, possessions, promises and relationships

- **D52, advice as a stance.** (2026-12-13)
  "Choose a stance toward a concrete possibility, then use the cards,
  words and delivery to make the case." Outcome: refines D47 and D48.

  Links: area game · amends fortune-teller D47 · amends fortune-teller D48 · draws on fortune-teller D46 · summary make a case for a stance on a concrete possibility

Mark on the next four choices: "i like all four recommendations!"

- **D53, overlapping circles.** (2026-12-13)
  "Generate overlapping circles around places, projects and households.
  Leave room for genuine outsiders." Outcome: refines D51.

  Links: area game · amends fortune-teller D51 · summary generate overlapping circles with room for outsiders

- **D54, two calendars.** (2026-12-13)
  "Advance the personal world through play, with several consultations
  able to share a day. Keep the public daily on the real calendar."
  Outcome: refines D49 and D51.

  Links: area game · amends fortune-teller D49 · amends fortune-teller D51 · summary personal days advance through play while the shared daily keeps real dates

- **D55, accounts and confidences.** (2026-12-13)
  "Let people misunderstand, keep confidences and pass along attributed
  gossip. Preserve what actually happened." Outcome: refines D51.

  Links: area game · amends fortune-teller D51 · summary distinguish events, mistaken accounts, confidences and attributed gossip

- **D56, writing for generated situations.** (2026-12-13)
  "Write reusable speech moves and vivid details, plus bespoke lines for
  especially meaningful moments. Generate the situation underneath."
  Outcome: refines D45 and D51.

  Links: area game · amends fortune-teller D45 · amends fortune-teller D51 · draws on fortune-teller D55 · summary compose speech from generated circumstances with occasional bespoke lines

Mark on the following two choices: "i like both recommendations!"

- **D57, shared everyday lives.** (2026-12-13)
  "Make everyday lives a shared Cosmograph capability. Each game supplies
  its own local culture, occupations and ways to play." Outcome: refines
  D51 and D53. The generator belongs in Cosmograph.

  Links: area game · amends fortune-teller D51 · amends fortune-teller D53 · summary share everyday lives through Cosmograph and author the setting and play in each game

- **D58, a guest is a copy.** (2026-12-13)
  "Keep separate worlds by default. Allow a deliberate, one-way guest
  copy with selected history." Outcome: refines D48 and D57.

  Links: area game · amends fortune-teller D48 · draws on fortune-teller D55 · draws on fortune-teller D57 · summary separate worlds with deliberate one-way copies of fictional guests and selected history

- **D59, tailoring a fortune.** (2026-12-15)
  “i would like to do for fortune telling what dressmaker the game did for
  tailoring.” “language instead of fabric, interpretations and linguistic
  dynamics arranged into a sort of language game where you contour your
  fortunes to your customers, and when you do good they can become long-term
  clients...!” Outcome: refines D46, D48 and D52. D50 still distinguishes
  an earned return from an invitation to stay. The editing moves above
  remain proposals.

  Links: area game · amends fortune-teller D46 · amends fortune-teller D48 · amends fortune-teller D52 · draws on fortune-teller D50 · summary shape the language of a fortune to fit a particular listener

- **D60, a different hand for each listener.** (2026-12-16)
  Prosody is “the bread and butter for sure.” The challenges have to
  be “of a different character, right? For each character.” Put together
  “using words a hand to deal to somebody” that “has bearing on their
  situation.” Represent the concern and the fortune “with the same
  language”. Ambiguity can give “extra points” when multiple readings
  qualify and the performance remains accurate and consistent. Aim for
  “figuring out more about the person such that you can make a better
  fortune next time”. Astrology is a possible source alongside tarot.
  Outcome: refines D2, D47 and D59. Specific scoring rules remain open.

  Links: area game · amends fortune-teller D2 · amends fortune-teller D47 · amends fortune-teller D59 · draws on fortune-teller D52 · summary judge prosody and bearing for this listener and reward qualified ambiguity

- **D61, read the relations already there.** (2026-12-16)
  “What you need is to read the existing semantic relations between
  words” and “The inference should be The player inferring what this
  person is about through understanding language.” Keep the breadth of
  arbitrary inputs: “12 words drawn from WordNet, like 100 rounds each
  time”. The wave analogy concerns how “all of these things matter to
  what the total thing is”. It does not prescribe algebra over words
  or authored combinations. Outcome: refines D26, D46 and D60.

  Links: area game · amends fortune-teller D26 · amends fortune-teller D46 · amends fortune-teller D60 · summary read existing word relations and leave personal interpretation to the player

- **D62, individuals and aggregates.** (2026-12-16)
  “the individual and the lineage is not a dichotomy” and “think of
  the lineage as, like, an aggregate step”. Individual values can come
  “through seeding, through displacing with authored content, or, you
  know, just essentially generating.” For Soothsayer, “Cosmograph doesn't
  have to do world generation.” Outcome: refines D51, D53 and D57.

  Links: area game · amends fortune-teller D51 · amends fortune-teller D53 · amends fortune-teller D57 · summary use individual histories and small aggregates independently of world generation

- **D63, craft multiplies interest at delivery.** (2026-12-20)
  “hmm. 3 sounds like you're betting long term on which way the customer's
  word graph would grow. which is not a bad idea. but i do think that
  the quality of the reading is judged at the delivery, and it matters
  how the customer would take it (perhaps in terms of how well they'll
  accept your fortune and grow their lexicon?), but it's judged by the
  rules of the game in terms of quality and value. so there are two
  axes: customer's interest and skill of the craft of words. plus if a
  customer isn't interested, why would they come back? skill is a
  multiplier of interest, really” Outcome: refines D47, D50 and D60.
  Subsequent consequences are not a second scoring occasion.

  Links: area game · amends fortune-teller D47 · amends fortune-teller D50 · amends fortune-teller D60 · summary judge wordcraft and customer interest at delivery with skill multiplying interest

- **D64, compose delivery on the page.** (2026-12-20)
  “Let me shape delivery on the page: stress, phrase boundaries and
  pauses. I can read and revise it without playing in real time.”
  Outcome: refines D59 and D60.

  Links: area game · amends fortune-teller D59 · amends fortune-teller D60 · draws on fortune-teller D63 · summary compose stress, phrase boundaries and pauses on the page without a real-time requirement

- **D65, reading the work without fishing for replies.** (2026-12-20)
  On trying a line aloud versus showing expressive cues while drafting:
  “1 would require a cost per try. The expressive cues of 2 aren’t necessary with good mechanics for communicating the quality and relevance of the reading. Probably each character should divulge some basic info… and perhaps different types of readings could yield different info… perhaps you could do an astro reading, a tarot reading, perhaps more”
  Outcome: refines D47. Make quality and relevance legible independently
  of the customer's expression. If the player can try a phrase on the
  listener, each try must cost something. This does not by itself choose
  that action, its cost or a catalogue of methods.

  Links: area game · amends fortune-teller D47 · draws on fortune-teller D60 · draws on fortune-teller D63 · draws on fortune-teller D64 · summary Show craft and relevance without requiring expressive cues. An audible trial would need a cost.

- **D66, the structure of the customer's world.** (2026-12-20)
  Mark chose different questions by method, with the visitor deciding
  what to say and sometimes mistaken, and clarified: “1, but naw, you’re basically figuring out the structure of the words that make up their reality and their tendencies. The best fortunes guide the customer to develop in an advantageous way and are delivered with great linguistic skill/mysticism, but i guess we’re generating flash fiction biographies from their graphs so that would be pretty hard to qualify.”
  Outcome: refines D52, D59, D60 and D65. Learn how words connect
  in this life and how the customer tends to act. Aim at advantageous
  development through skillful, mystical delivery. The qualification
  of advantage is open; D63's two axes and time of judgment stand.

  Links: area game · amends fortune-teller D52 · amends fortune-teller D59 · amends fortune-teller D60 · amends fortune-teller D65 · draws on fortune-teller D55 · draws on fortune-teller D63 · summary Different methods open questions about one person's associations and tendencies. A fine fortune helps them develop.

- **D67, trying a phrase is a social act.** (2026-12-20)
  “Let me try lines aloud at a social cost. Nell remembers them, and fishing or contradicting myself can strain trust.”
  Outcome: refines D65. Private composition is free. The listener can
  remember attempts apart from the final reading. Social consequences can
  follow even a discarded phrase. Delivery alone judges the reading.

  Links: area game · amends fortune-teller D65 · draws on fortune-teller D55 · draws on fortune-teller D63 · draws on fortune-teller D64 · summary Trials aloud enter listener memory and can strain trust. Private revisions remain private.

- **D68, availability follows real time.** (2026-12-20)
  Mark: “I think animal crossing has the right idea here, of synchronized real time and selective availability. That or it’s time budget and resource economy hell”
  Clarified: “Real time controls who’s available and the visiting sky. Personal stories wait for me, so I can miss a visitor’s hours without losing the chance to advise them.”
  Outcome: refines D54. Keep the real public daily. Do not charge
  appointments, shuffle counts or editing minutes against a personal day.

  Links: area game · amends fortune-teller D54 · draws on fortune-teller D49 · summary Real time sets availability and sky. Missing a window does not exhaust a visitor's story.

- **D69, the conversation and the continuing world.** (2026-12-20)
  “Keep the conversation as it began, but let the world move on. The reading still earns its judgment and can affect trust or future choices, not an opportunity that already closed.”
  Outcome: applies D63 and refines D68. Preserve the accepted visit and
  its sky. D70 specifies the exception for deadlines directly at stake.

  Links: area game · amends fortune-teller D68 · draws on fortune-teller D63 · draws on fortune-teller D67 · summary Preserve the accepted sitting while other events proceed. A reading cannot undo closed opportunities.

- **D70, suspend the deadlines at stake.** (2026-12-20)
  Mark: “Grace period for if you are in the middle of a session when a deadline passes, or the suspension of deadlines generally in session?”
  Chosen: “Suspend deadlines directly at stake in this consultation until I deliver or end it. A saved, unfinished reading can resume. Unrelated events keep moving.”
  Outcome: refines D69. A relevant open deadline cannot expire during
  the sitting, including across save and resume. End or delivery releases
  it. This replaces a hard cutoff for the consulted decision only.

  Links: area game · amends fortune-teller D69 · draws on fortune-teller D43 · draws on fortune-teller D64 · summary Hold the consultation's own deadlines through resume until delivery or explicit end. Leave unrelated events running.

- **D71, language determines the reading count.** (2026-12-20)
  Mark: “the number of interpretations that makes sense should be linguistically determined period.”
  Outcome: refines D60 and D63. Craft counts distinct supportable
  readings, including unheard ones. Recognition informs interest;
  disclosure decides what is said back. Rerun the same performance
  with a changed audience: its linguistic reading count must hold.

  Links: area game · amends fortune-teller D60 · amends fortune-teller D63 · summary Determine distinct readings by language, independent of recognition and disclosure.

- **D72, every public trial costs trust.** (2026-12-20)
  Chosen: “Charge for each public try. Add strain for reversing advice without new evidence or repeating a probe after the visitor declined it.”
  Outcome: refines D67. A retry of one message is one utterance. A
  deliberate second performance pays again. Rephrasing the same advice
  is not by itself grounds for extra strain.

  Links: area game · amends fortune-teller D67 · draws on fortune-teller D65 · summary Charge every public try and add strain for an unsupported reversal or pressing a refused probe.

- **D73, two routes to one concern.** (2026-12-20)
  Chosen: “Tarot follows choices, relationships and obstacles. Astrology asks about habits, recurring situations and timing. Both can lead to the same concern.”
  Outcome: refines D66. Keep the source of each question distinct from
  the identity of the concern. Count a concern once for interest.

  Links: area game · amends fortune-teller D66 · draws on fortune-teller D60 · summary Give tarot and astrology distinct questions about the same life.

- **D74, generated visitors are the ordinary case.** (2026-12-20)
  Mark: “the general, procecural, random masses of characters should be the main thing, right? keeping that from getting stale? and not limiting the language tools at your disposal!”
  Outcome: refines D62. Generate the population. Distinctive written
  visitors can coexist with it. Compare voice, relationships, histories,
  constraints and actual options across seeds, not just names. The
  same language tools apply to everyone.

  Links: area game · amends fortune-teller D62 · draws on fortune-teller D53 · summary Generate ordinary visitors and use the same reading machinery for individually authored people.

- **D75, what earns a return.** (2026-12-21)
  Mark: “A useful thought or prized turn of phrase earns a return from an interested visitor. Low trust limits what they'll share next time.”
  Outcome: refines D50, D63 and D72. Interest is necessary. Neither a
  useful thought nor a prized turn requires the other. Spending trust
  affects later disclosure independently of earning a return.

  Links: area game · amends fortune-teller D50 · amends fortune-teller D63 · draws on fortune-teller D72 · summary Earn a return through usefulness or expression; low trust limits later disclosure.

- **D76, a decision at delivery, an outcome after departure.** (2026-12-21)
  Mark chose option 1, act at delivery if ready: “i think 1 is cool, but i would also be ok with just showing the outcome after the reading... like the client expresses how they feel about it, leaves, then you look in your crystal ball on the table and see how it goes for 'em (plus maybe an overview of what you know about the customer plus the reading's new additions? like what's been revealed of their graph?)”
  Outcome: refines D52 and D69. The customer's own decision is distinct
  from what they tell the player and from the grade. A client can remain
  undecided. Opening the crystal ball cannot decide the matter anew.
  **Reading, not ruled:** let the player inspect the outcome alongside
  earlier and newly shared associations. The ball cannot reveal
  confidential premises merely because they influenced a decision.

  Links: area game · amends fortune-teller D52 · amends fortune-teller D69 · draws on fortune-teller D55 · draws on fortune-teller D63 · draws on fortune-teller D66 · summary Decide when ready at delivery and review the outcome after the client leaves.

## Findings

- 2026-12-21. In `soothsayer/web/practice.js` the earlier return rule
  accepted any nonzero interest. `soothsayer/web/review.js` now tests
  usefulness and expression independently of the delivery score. The
  local community's property dealings use actual admissions in
  `soothsayer/src/market.rs`; not every consultation has an executable
  world action. The known graph is limited to disclosed accounts.

- 2026-12-20. In `soothsayer/web/customer.json` Nell's opening mentions
  five o'clock. Her background also discloses the promise. The booth
  displays both and `web/booth.js::renderPair` writes a full reply
  before delivery. A player can read several answers by changing links.

- 2026-12-16. `soothsayer/scripts/study/graph.mjs` follows directed
  lexical and synset links without switching senses at an identical
  spelling. `analyse.mjs` compares depth profiles and detects when
  even the tied shortest routes into a word require incompatible senses.
  In the [hundred draws](archive_docs/receipts/2026-11-11_fortune_teller_plan_receipts.md#twelve-words)
  middle depths distinguished every draw. Broad hubs and usage examples
  often made routes shorter. Connectedness by itself is weak evidence
  for a narrative. The study does not identify an optimal game radius.

- 2026-12-16. Soothsayer `src/lib.rs` scans the first dictionary
  pronunciation against iambs. `web/booth.js` reports rhythm on sentence
  forms; linked forms report pronunciation coverage. `web/word-cloud.js`
  returns a gloss and nearby broader words, losing the selected sense ID.
  `web/nell-reactions.js` reduces that evidence to a concern shared by
  many senses. [Clock and timing probes](archive_docs/receipts/2026-11-11_fortune_teller_plan_receipts.md#clock-reading-timing-and-false-matches)
  show why the scan and the concern label cannot judge a double meaning.

- 2026-12-15. The booth in `soothsayer/web/booth.js` orders linked finds
  by position. In `web/nell-reactions.js`, `nellPairReaction` quotes them
  in order but gives each directional relation a fixed suggestion, then
  uses the first recognized concern. When only one is recognized, swapping
  the finds changes the quotation and leaves the advice intact. This is
  the gap between connecting words and interpreting a direction (D59).
  [Offline and reversal checks](archive_docs/receipts/2026-11-11_fortune_teller_plan_receipts.md#offline-booth-and-direction).

- 2026-12-13. Isocosm `2e438b29`, paths under
  `isocosm/shared/cosmograph/src/`. `quickstart.rs` admits authored
  founders; `social/ladder/` reads people and households. Household members
  are a tenant and qualifying co-resident kin. `social/asks.rs` records
  the answer even for `Social::Consider`; preview with a pure query, not
  that command. `social/willing.rs` exposes the non-writing work evaluation.
  `goals.rs` reads explicit goals. `knowing.rs` limits event readings to
  Helped and Betrayed. Report requires a held account, which does not
  establish permission. `knowing/telling.rs` can copy a topic's reports
  in bulk. `isocosm/eponym/crates/eponym-play/src/contract.rs` uses requests
  and reports; `isocosm/crates/isocosm-native/src/endpoint.rs` uses telling. See the
  [native check](archive_docs/receipts/2026-11-11_fortune_teller_plan_receipts.md#cosmograph-social-readings).

- 2026-12-13. In Soothsayer `5b78430`, `web/reading-world.js` states the
  twins' tie in prose. `web/walk-in-reactions.js` has eight concern entries
  per situation, forty for five situations. Handwriting this cross-product
  for each new predicament would multiply work. A separate
  [synthetic check](archive_docs/receipts/2026-11-11_fortune_teller_plan_receipts.md#shared-help-and-causal-claims)
  found that sharing a helper is insufficient to infer a conflict and
  that checking each promise alone misses some joint conflicts.

- 2026-12-13. Soothsayer `5b78430`, [walk-in and reaction probes](archive_docs/receipts/2026-11-11_fortune_teller_plan_receipts.md#walk-in-identity-and-reaction-probes).
  `generatedClient` spreads Nell's defaults into every walk-in, including
  her age and taste. `web/nell-reactions.js` misses bare "trust", a theme
  in both the garden and postcard situations and on 62 of 156 orientations.
  In `web/walk-in-reactions.js` even one recognized concern yields curiosity
  or delight in every scene. This mood cannot distinguish a performance
  worth returning for. `web/booth.js` hides delivery for pairs and chains
  and saves the focused link as the main reply alongside the chain's six
  replies. Focus is an editing choice, not a statement of intent.

- 2026-12-13. In the released booth, `web/reading-world.js` draws a name,
  voice and palette separately from the situation, which supplies the
  occupation. `web/booth.js` keys a save by the seeded encounter. This
  reopens one visit but cannot give one person several visits. Both pair
  and chain show the active pair's full reply while composing and repeat
  it on delivery. These are gaps in continuity and performance.

- 2026-11-13. The misaki lexicons checked as a third dictionary (version
  0.9.4 as bundled in `loqui-g2p` 0.4.0; receipts file):
  - Provenance is undocumented. The misaki repository is Apache-2.0 and says
    nothing about where the "gold" and "silver" dictionaries came from, what
    the tiers mean, or whether the data has its own licence (reported by a
    web lane from the README, LICENSE, EN_PHONES.md and data listing).
  - Size: gold 89,359 usable US words, silver 93,361, 4,321 in both. They
    carry primary and secondary stress marks.
  - They are not a copy of CMUdict or of Wiktionary. On words CMUdict has,
    gold matches CMUdict 77.9% and Wiktionary 79.8%, the level two
    independent human sources reach (82.1%), and puts primary stress on the
    same vowel as CMUdict 96.0% of the time (silver 97.0%).
  - On words CMUdict lacks, against Wiktionary: gold 68.4% exact, 5.6%
    phone error; silver 73.3%, 5.4%. LibriSpeech's guesses score 52.0%,
    11.7% on their list. So these read as dictionary-grade, not guesses.
  - Coverage of WordNet's 36,701 single words missing from CMUdict: gold
    57.6%, gold or silver 65.5%. CMUdict with gold reaches 77.4% of single
    words; with silver 81.6%; with LibriSpeech's guesses as well, 84.1%.

- 2026-11-13. Guesser trial (D40), 11,036 LibriSpeech-only words that
  Wiktionary US also has, stress ignored (receipts file):
  - LibriSpeech's own entries: 52.0% exact, 11.7% phone error.
  - `grapheme_to_phoneme` 0.1.0 (Rust port of a 2020 neural model, ARPAbet
    with stress, BSD-4-Clause): 43.7%, 18.2%. Worse than the mark.
  - `loqui-g2p` 0.4.0 (MIT; misaki lexicons then a small neural model, both
    Apache-2.0 by its NOTICE): 65.2%, 7.8% overall, but 7,840 of the words
    are in its lexicons. On the 3,194 words outside them, where its guesser
    works alone: 48.0%, 15.1%, against LibriSpeech's 44.7%, 15.7% on the
    same words. A small gain, not a different class.
  - `g2p2-core` 0.3.0 (pure Rust joint n-gram, 100 languages) ships no
    models and its model repository could not be reached; not trialled.
  - Where LibriSpeech and `grapheme_to_phoneme` give the same phones (5,039
    words) they are right 75.1% of the time, near the 82.1% two human
    sources reach; where they differ, 32.6% and 17.3%. Agreement between
    independent guessers is a usable confidence signal.
  - The misaki lexicons inside `loqui-g2p` hold 7,840 of these words with
    stress marks. Their provenance and what "gold" and "silver" mean are not
    yet verified; if sound, they are a third dictionary, not a guesser.
  - No stress accuracy has been measured for any guesser: Wiktionary's files
    lack stress, and the pretrained models have seen CMUdict.

- 2026-11-13. Measured, the LibriSpeech lexicon against CMUdict (receipts
  file): 66,016 words are in both, and 97.0% of those share an identical
  pronunciation; 133,984 words, two thirds of the file, are in LibriSpeech
  only. Its page says "some of which G2P auto-generated" and gives only a
  page-level "License: Public domain", with no licence file and no statement
  of where the rest came from. The LibriSpeech-only words are taken to be
  the generated ones. This reopens D33, which chose it as a second
  dictionary.
- 2026-11-13. Measured, Wiktionary pronunciations (WikiPron, US and UK broad
  files, CC BY-SA 4.0 material) as a yardstick and a source:
  - The files carry no stress marks, so they cannot feed Mora as they are;
    stress would have to be supplied some other way.
  - Yardstick, stress ignored, best of listed variants, against Wiktionary
    US. Control, CMUdict's own words: 82.1% exact, 3.6% phone error.
    LibriSpeech-only words: 51.9% exact, 11.8% phone error (53.3% and 10.0%
    on the WordNet words among them). That is the mark a better guesser has
    to beat, and it says nothing yet about stress.
  - Coverage of WordNet's 36,701 single words missing from CMUdict:
    Wiktionary US has 9,972 (27.2%), US or UK 11,248 (30.6%). Of the 23,126
    in neither CMUdict nor LibriSpeech, Wiktionary has 5,358 (23.2%).
    CMUdict with Wiktionary reaches 63.0% of single words; adding the
    LibriSpeech guesses, 74.2%.

- 2026-11-11. The draw crate is cut (D11): `crates/cleromancy-draw` holds the
  shuffle record, the permutation and orientations, and `canonical_digest`;
  it depends on `blake3`, `serde` and `serde_json` only and compile-checks
  for `wasm32-unknown-unknown`. `src/reading/shuffle.rs` keeps field
  validation, receipts and sealing, and reaches the method through the
  `ReplayDeck` trait. `tests/shuffle_golden.rs` pins five cards captured from
  the code before the cut and passes after it.
- 2026-11-11. `tests/derived_selection.rs` is gated on the `legacy-receipts`
  feature and runs no tests by default, so F0's done-condition names a test
  that only proves anything with that feature on.

- 2026-11-11. Measured, Open English WordNet 2025 against Knot's bundled
  CMUdict (run details in the receipts file):
  - 127,311 distinct lemmas, 107,519 synsets, 234,810 synset relations,
    120,254 sense relations.
  - Of 68,869 single plain words, 32,168 (46.7%) have a CMUdict
    pronunciation. Of 58,442 phrases and hyphenated forms, 43,834 (75.0%) are
    pronounceable part by part. Overall 59.7%. The gaps include ordinary
    words ("gargle", "expository", "conjunct" were confirmed absent from the
    dictionary file by hand), so D30's second source is needed, not optional.
  - The whole graph as integer-coded structure (lemmas, synset membership,
    typed synset relations; no definitions or sense relations) is 5.8 MB, or
    1.6 MB gzipped. The pronunciations for every covered word are 1.0 MB, or
    0.3 MB gzipped. Both fit in the client with room to spare; D29's choice
    is back with Mark.
- 2026-11-11. Measured, coverage of WordNet's 68,869 single plain words
  (receipts file):
  - CMUdict 46.7%; MFA US ARPA 60.0%; LibriSpeech lexicon 60.1%.
  - CMUdict with either one 66.4%; all three together also 66.4%. MFA and
    LibriSpeech cover almost exactly the same words, so one of them is
    enough. With phrases counted part by part, the best combination reaches
    73.6% of all 127,311 lemmas.
  - "gargle", "expository" and "conjunct" are in both new sources.
  - 23,126 single words remain in none of the three. A sample is mostly
    technical or rare ("anaplasmosis", "pentoxifylline") with some ordinary
    ones ("lowercase", "homograph", "timpanist", "semiskilled"). These are
    what D30's guess, or a Wiktionary-derived source, would have to supply.
  - The LibriSpeech page says some of its pronunciations are themselves
    machine-generated; which ones is not marked in the file.
- 2026-11-11. Survey of open pronunciation sources (D32), reported by a web
  lane from project pages and licence files; nothing downloaded, no coverage
  measured, and not re-read by hand:
  - Candidates. The Montreal Forced Aligner "English (US) ARPA" dictionary
    v3.0.0: 199,858 words, ARPAbet with stress, CC BY 4.0; where its
    pronunciations come from is not stated. The LibriSpeech lexicon (OpenSLR
    11): listed "Public domain", 5.6 MB, a 200K-word vocabulary, "some of
    which G2P auto-generated". Moby Pronunciator II: public domain by the
    author's grant, its own notation with stress.
  - Share-alike. WikiPron and other Wiktionary extractions are CC BY-SA 4.0
    material in IPA; shipping anything derived from them carries that
    licence.
  - Excluded. Unisyn (non-commercial only), CELEX and PRONLEX (licensed
    corpora), espeak-ng (GPL-3.0), ipa-dict en_UK (GPL-3.0 source); ipa-dict
    en_US and cmudict-ipa are CMUdict conversions and add no words.
  - Guessers for words no dictionary has: the MFA US ARPA model (CC BY 4.0,
    17.69% word error rate on held-out words) and g2p-en (Apache-2.0,
    ARPAbet with stress).
- 2026-11-11. The stack already holds both lexical sources D25 needs, in
  `knot-editor`. `crates/mora-cmudict` bundles CMUdict (135,010 lines,
  3.6 MB, BSD-2-Clause, terms in `LICENSE-CMUDICT`) as a pronunciation
  provider for Mora. `crates/knot-composition` has `knot-wordnet-import`,
  which converts a caller-supplied Open English WordNet file into a JSON
  subset of chosen lemmas and their one-hop neighbours, "without recursive
  graph expansion", carrying the CC BY 4.0 attribution. It fetches nothing;
  the WordNet XML must be supplied locally.
- 2026-11-11. D25 opens the word bank beyond a few hundred words, which
  withdraws the earlier finding that only a closed bank needs pronunciations.
  Every word a player can choose needs a CMUdict pronunciation for Mora to
  score it. Devvit's client cannot fetch from outside, so the word graph and
  pronunciations ship in the app or come from its own server (10 MB response
  limit).
- 2026-11-11. A word graph rooted at each card's associations offers a rule
  for D2's card fit that needs no separately authored tags: how near a chosen
  word is to the card's own words. Not ruled.

- 2026-11-11. D21 as worded cannot produce the Moon as a customer's planet,
  since the Moon is one of the seven and is the reference. How often each of
  the other six comes up, and how long the runs are, has not been measured;
  Turquet can measure it over a year before the rule is fixed.

- 2026-11-11. Cleromancy ships no card art: `assets/` holds fonts only, and
  both decks are text. D20 therefore means 78 new faces, the largest art job
  in the window; how they are made is an open question.
- 2026-11-11. From memory, not checked against sources: the 1909
  Waite-Smith art is public domain in the US and, since the end of 2021, in
  life-plus-70 countries; U.S. Games Systems claims its 1971 recolouring and
  holds marks on the "Rider-Waite" name. What the game calls the deck should
  be checked before submission.

- 2026-11-11. The root `README.md` (line 80) says authored spread templates
  take 1 to 12 positions. The bound was not found in source by a quick search,
  so the two-, four- and five-card spreads of D14 are unverified against the
  code. The fixed three-card spread and the seeded full-deck shuffle with
  upright and reversed orientation are in `src/reading/shuffle.rs`.

- 2026-11-11. `cargo check --lib --target wasm32-unknown-unknown --locked` in
  `crates/turquet` finishes clean (six lint warnings). This is a compile
  check; nothing was run in a browser. Turquet's dependencies are `hifitime`
  and `sofars` only.
- 2026-11-11. The seeded draw is not separable as it stands. It lives in
  `src/reading/shuffle.rs` (320 lines) and `src/reading/engine.rs` (472
  lines), which import `ContextSnapshot`, `Field`, `SealedEnrichment` and the
  `moirai` modules, and the package that builds them (`core/Cargo.toml`)
  depends on Mere, Dramatis, Eidetic's `muniment` with `redb`, Graphshell and
  Seiche. D9's option 2 needs the draw reachable without that cone; how is
  an open question below.

- 2026-11-11. Mora (`knot-editor/crates/mora/README.md`) scores sound only:
  syllables, weight, meter with partial fit ("Scansion reports how much of a
  line fit"), perfect and slant rhyme, assonance, consonance, alliteration. It
  is `no_std` with zero dependencies and ships no pronunciations; it parses
  CMUdict's format. It is "not a semantic analyzer", which is why the card side
  needs its own tag rule (D2).
- 2026-11-11. A templated fortune draws on a closed word bank, so the game
  needs pronunciations only for that bank, not a whole lexicon. The licence of
  any pronunciation source is not yet checked.
- 2026-11-11. The Moon changes sign about every 2.3 days and its phase cycle is
  29.5 days. A taste read from the sky alone would be nearly the same on
  neighbouring days. Under the original D3, a session covered consecutive
  days. D49 now separates the archive from the three offers.
- 2026-11-11. Reported by a read-only sweep and not yet verified against the
  code: public-seed derived readings replay byte-equal
  (`tests/derived_selection.rs`), and Turquet names no WebAssembly target.
- 2026-11-11. `developers.reddit.com` could not be read from this session
  (blocked for both the fetch tool and the browser pane). The facts below come
  from the docs sources at `github.com/reddit/devvit-docs` (main, read by a
  fetch lane the same day; not re-read by hand).
  - WebAssembly is never named. The client requirement is "HTML/CSS/JS only".
    The Unity quickstart ships `SampleGame.wasm.unityweb` as a client asset and
    names Unity games already running, so a wasm module in the client is
    indicated, not stated. Proving it is an F0 item: load one in a playtest.
  - Client: no external requests ("locked down to the webview domain via
    CSP"); calls go to the app's own `/api/` endpoints. `localStorage` clears
    on every app update, so streaks and history belong in Redis.
  - Server: a serverless Node endpoint, CommonJS bundle, "cannot use `fs` or
    external native packages". 30 s per request, 4 MB payload, 10 MB response.
    Whether wasm runs there is not stated.
  - Storage: Redis (strings, hashes, sorted sets), siloed per subreddit
    installation; 100 MB unpublished, 5 GB published. Leaderboards are sorted
    sets.
  - Daily post: a `scheduler` task in `devvit.json` with a five-part cron
    calling `reddit.submitCustomPost()`. Cron time zone is not stated.
  - Sharing: a score comment must be made by the user, on an explicit button
    press, as a reply to a single stickied comment, or top-level only with a
    custom message from the user. Posting as the user works only after app
    approval; before it, content comes from the app account.
  - Layout: inline posts are 320 px or 512 px tall, about 288 to 880 px wide;
    no scrolling inside an inline webview; expanded mode only on a user
    action; a custom first screen is required.
  - Review: playtest and private upload need no approval; a published version
    is unlisted by default and each version is reviewed again. Stated review
    time is "1-2 business days" on one page and "approximately one week" on
    another. Using external fetch adds a domain review plus Terms and a
    Privacy Policy.
  - Rules: no third-party IP or clones, no Reddit trademarks or Snoo, no
    gambling apps; delete stored user data when a user's content or account
    is deleted. `devvit publish` sends a source archive; Rust sources outside
    the project are included with `additionalSourceRoots`.

## Progress

- 2026-12-21. D75–D76. The local booth separates the return, the next
  sitting's disclosure, the listener's judgment and what can be seen
  in the crystal ball. The Cosmograph-backed residents have a finite
  family of loans; the guest copy is a restricted booth-to-booth format.

- 2026-12-20. D71–D74. Soothsayer now draws ordinary visitors and
  distinguishes linguistic readings, recognition and disclosure. See
  `soothsayer/design_docs/2026-12-20_whole_reading_plan.md` for live
  coverage, limits and tests. The shared community remains open.

- 2026-12-20. D68–D70 separate visiting hours, personal stories and
  deadlines protected by an accepted consultation. Scheduling remains in design.

- 2026-12-20. D66–D67 distinguish a person's word graph from its
  telling and a spoken trial from a draft. Qualification remains open.

- 2026-12-20. D65 separates feedback on writing from a customer reply.
  The released pair editor still displays the reply.

- 2026-12-20. D63–D64 replace the additive scoring proposal and leave
  later reactions distinct from delivery. On-page timing is ruled.
- 2026-12-20. Linked the game's whole-reading replacement plan. The
  released booth and the standalone word studies remain distinct.

- 2026-12-16. Soothsayer `2cade7e` compares both accounts for all
  hundred draws and shows the effect of 1,200 individual omissions.

- 2026-12-16. The offline hundred-lives reader and paired controls landed
  in Soothsayer `ada597a`. See “Read a hundred lives” in its README.

- 2026-12-16. D61–D62. The separate full-lexicon explorer reproduces
  the hundred draws and accepts custom inputs. No character generation
  or scoring rules were added to the booth.

- 2026-12-16. D60 records the character of the challenge. Compared the
  released scanner and reaction rules with the proposed scorecard.
  The new judge and performance controls remain design work.

- 2026-12-15. Confirmed the M4 source matches the latest of three booth
  releases on upstream main.
  Confirmed the offline pair and chain still play and reopen. D59 records
  the language game. The released booth saves individual visits; earning
  a return and keeping regulars remain in design.

- 2026-12-13. D57 and D58 settle generation ownership and the one-way
  guest boundary. Adoption is planned, not implemented.

- 2026-12-13. D53–D56 settle community formation, calendars, attributed
  speech and writing. Mapped potential reuse in Cosmograph. No dependency
  or world transfer was added.

- 2026-12-13. D49–D52 settle the opening, invitation, connected lives and
  stance. The generation rules above are design proposals. The only new
  executable check was an independent probe of competing commitments.

- 2026-11-17. Soothsayer `5b78430` expands new hands to the complete
  78-card deck, with 156 original upright/reversed game interpretations.
  Card identities and ordering follow Cleromancy's RWS complete reflective
  deck at `ba7442a`; product interpretations and provenance live in
  Soothsayer's `web/tarot-deck.json`. Saved hands record their deck edition;
  earlier eight-card saves keep their original mapping and interpretations.
  All orientations have at least seven explorable WordNet content words.
  Four Rust tests include seven-card uniqueness, replay, all-card/orientation
  reachability and legacy draw regressions. The Devvit bundle builds.
  Firefox verified an older saved reading, a new upright/reversed pair,
  and a complete seven-card chain through reload in the fresh-checkout
  standalone file. Downloadable playtest `booth-preview-v0.3.0` packages
  that source; Reddit-hosted and other-computer execution remain unverified.

- 2026-11-17. Soothsayer's accumulated game work is committed at
  `a877d68`. Downloadable playtest `booth-preview-v0.2.0` packages the
  walk-ins, sense-specific reactions, WordNet orbit, direct word selection,
  five comparison relations and seven-card chains into one offline HTML
  file. The repository README links to that version.

- 2026-11-17. Local walk-in reactions now combine sense-derived concerns
  with five situation vocabularies and three personality voices. Interpretation
  links extend beyond the seven initial themes to available WordNet content
  words and inflected forms. The cloud has directional relation descriptions,
  a centered spring orbit with draggable neighbors, and a list view. The
  comparison vocabulary adds leads-to, shelters and becomes. A seven-card
  chain draws distinct cards from the prototype's eight-card deck and
  preserves its six connections and delivered responses. Firefox exercised
  Baxter's expanded interpretation links and orbit, and Alonzo's complete
  seven-card reading through a reload.

- 2026-11-17. Nell's local pair reaction now uses each selected word's
  WordNet definition and up to two levels of broader concepts. Authored
  rules recognize money, promises, doubt, resolve, change, work, time and
  choices, with distinct echo and tension responses for her lease decision.
  Unfamiliar pairs have puzzled responses. Firefox verified that the same
  pair `doubt / change` changed its reaction when `change` switched from a
  transition to coins. The offline build reopened with its delivered
  response intact.

- 2026-11-17. Local two-word reading prototype in `repos/soothsayer`.
  Each WordNet find sits beneath its source card. Echo and tension controls
  change the connection, portrait cue and dialogue while composing. The
  reaction families are authored for this interaction trial. In Firefox,
  Nell reacted differently to the same pair under each relation. Replacing
  one word updated the pair. A separate walk-in reopened with both the
  draft connection and, after delivery, the completed reading intact.

- 2026-11-16. Local WordNet cloud in `repos/soothsayer`. The pinned Open
  English WordNet 2025 export converts to a 4.9 MiB compressed browser
  asset, with definitions, 107,519 synsets, 234,810 synset links, and
  120,254 word-sense links. Keywords in card interpretations open the
  intended meaning, with other senses selectable. In Firefox, the cloud
  followed `change` to `natural event`, followed the trail back, switched to
  the money sense, and preserved the reading's draft on close. The web and
  offline builds were both exercised.
- 2026-11-16. The cloud now places real WordNet words and phrases into the
  current fortune. It retains the interpretation word and link count for
  an uninterrupted trail. In Firefox a three-card fortune used
  `period of time`, `dubiety` and `resolve`. The pronunciation provider
  lacked `dubiety`; the fortune still delivered, and the rhythm breakdown
  reported coverage of two of three lines.

- 2026-11-16. Local prototype of all three game gates in
  `repos/soothsayer`. A versioned walk-in seed combines ten identities and
  five scenario archetypes. Card interpretations and the authored phrase
  bank supply the semantic graph. An animated portrait responds during
  composition; concern, voice, delivery and seeded variation shape the
  finished line. In Firefox, a walk-in reopened with the same identity and
  question. Nell leaned in for a quiet delivery of a fortune about a very
  small parade, then said she had rather liked hearing it. The larger
  lexical source, richer character art, nominations and weekly promotion
  remain open.

- 2026-11-15. Soothsayer's source and Devvit foundation are on
  `merely-made/soothsayer` at `9ac1fac`. The build produces the inline
  invitation, expanded booth and a moderator-only action to create a test
  post. The separate offline package embeds the same client and WebAssembly
  in one HTML file. Running inside a Reddit post remains an F0 check.

- 2026-11-15. The local `repos/soothsayer` booth runs Nell Varga's first
  visit. Its WebAssembly module uses the published draw, Mora and CMUdict
  sources. The slice has eight cards, eight authored lines, three selectable
  spreads and local browser persistence. Card fit uses authored tag overlap
  for this slice. The full WordNet graph, sky-derived profiles and Devvit
  playtest remain open. In Firefox, fourteen shuffles reached Nell's
  mail-order line. Reload recovered the partially revealed hand and later
  the delivered reading with both scores.

- 2026-11-13. F0, draw crate landed: `crates/cleromancy-draw` cut and the
  application switched to it. With `legacy-receipts` on, `derived_selection`
  3, `shuffled_deck` 4 and `shuffle_golden` 1 pass; the `core` package's
  library compiles; clippy, the line ceiling and the dependency bans pass.
  `repos/soothsayer` exists locally with a README only. Not run:
  `embedded_authority_guest`, whose helper builds the authority guest with
  `--locked` now that no lock is tracked. `core`'s test targets not
  compiling is the divination plan's finding of 2026-11-12, not this change.

- 2026-11-11. Plan founded from one design session; D1 to D34 recorded.
  WordNet and pronunciation coverage measured.
  Devvit limits read; Turquet compile-checked for wasm. Nothing built.
