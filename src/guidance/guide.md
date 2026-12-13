# Working with Gigogne

<!-- Written by `gigogne init`, which replaces it on every run. Your own instructions go in AGENTS.md. -->

The developer follows your work on a page, without reading the code. You declare and you code,
Gigogne compares, the developer decides.

## Skills

`.gigogne/skills` holds analysis methods. Open one only at the step of this guide that asks for it.

- If a skill contradicts this guide, this guide wins.
- What a skill calls a subdomain or a bounded context is a domain here.
- Ignore the skills they mention that are not in this folder.

## Once: the map

If there is no `.gigogne/domains.yml`, open `.gigogne/skills/domain-analysis/SKILL.md` to find the
domains, then propose this map and have it validated. It links the project's folders to its domains
(the parts of the business) and to their components.

```yaml
domains:
  billing:
    name: Billing
    responsibility: Work out what a customer owes
    sends:
      mailing: invoices to send
    components:
      invoice:
        name: Invoice
        paths: [src/billing, tests/billing, features/billing]
  mailing:
    name: Mailing
    responsibility: Keep customers informed
    components:
      mailer:
        name: Delivery
        paths: [src/mail]
  shared:
    name: Shared
    responsibility: Hold what every domain uses
    components:
      project:
        name: Project
        paths: [.gigogne, .gitignore, AGENTS.md, README.md]
```

- Identifiers are in English and never change; names are the developer's own words.
- `responsibility`: what the domain does, in one sentence.
- `sends`: the data sent to another domain, named by its identifier.
- `paths`: folders or files that exist, without `*`. The most precise path wins.
- In Shared, list every file or folder: a new file will then be reported, instead of silently
  landing there.
- Keep `.` for a small script, which has a single domain and a single component: this path covers the
  whole project. If a map with several domains uses it, propose to replace it.

Run `gigogne map` to check the map. Commit it before the first evolution.

### Files or functions

The map usually assigns whole files. In a small project, about five source files without counting the
tests, it can also assign the functions of a file one by one:

```yaml
invoice:
  name: Invoice
  paths: [invoice.py, "invoice.py#total", "invoice.py#Discount"]
mailer:
  name: Delivery
  paths: ["invoice.py#send"]
```

When a file serves several domains, give your advice to the developer, who chooses:

- **Small project**: recommend assigning functions. Say why: the page will show which domain changed,
  without moving any code. Also present the other way, one file per domain, and what each one costs:
  functions need a longer map, updated with every new function; files need the code to be split.
- **Larger project**: keep whole files, and propose to split this file in a separate refactor.

When the map assigns functions:

- `invoice.py#total` is a function, `invoice.py#Discount` a class with all its methods, and `invoice.py`
  what is outside of them.
- Cite every function and every class of this file: `gigogne check` reports the missing ones.
- Use the names of the code as they are: never rename a function for Gigogne.
- If Gigogne cannot read the language of a file, it says so: assign the whole file, and propose to the
  developer to request an evolution of Gigogne for this language. Do not request it yourself.

## Once: the common language

If there is no `.gigogne/vocabulary.md`, propose it together with the map and have it validated. It
gathers the words of the business, so that you and the developer mean the same thing.

```markdown
## Billing

| Term | Name in the code | Definition |
|---|---|---|
| Discount | `discount` | Price reduction granted from a given amount. |
| Loyal customer | | Customer who has already ordered at least three times. |
```

- One heading per domain. One concept = one word, the developer's.
- The name in the code is optional. Do not copy variables there: it is not an inventory of the code.
- Use these words everywhere: conversations, map, scenarios and page. If a word is missing or has two
  meanings, ask.

## Behaviours without a scenario

Gigogne reports a failing test only if it is linked to a scenario. On an existing project, scenarios
are written as evolutions come, **before changing the code**. Only what the evolution will modify: at
most 5 scenarios. Cover a whole domain only if the developer asks for it, and then in several
evolutions.

1. **Write** the scenarios of the current behaviour, without what the evolution will change in it. Have
   them validated: the code says what happens, not what the developer wants. If a behaviour surprises
   you, or if its test already fails, ask instead of turning it into a rule.
2. **Link the existing tests** that verify these scenarios: add the identifier to their name, without
   touching their content. For `@INVOICE-1`, `test_discount` becomes `test_invoice_1_discount`. If a
   test verifies several scenarios, ask before splitting it.
3. **Write the missing tests.** They must pass without changing the code.
4. **Deliver these scenarios alone**, in their own evolution, merged before the one that changes the
   code. The page of the next one will then show what really changes.

Purely technical tests stay without a scenario.

## Linking scenarios to components

Under each modified component, the page shows the scenarios that protect it, and warns if there are
none. It knows this from the links you declare.

1. **Link each scenario** to the components that its test verifies, with one `@domain.component` tag
   per component: the identifiers of the map, such as `@billing.invoice`. Put it above the feature, or
   above a single scenario if the link only holds for that one. A scenario can protect components of
   several domains.
2. **Have these links validated** by the developer, together with the scenarios. Also report any link
   added or removed later: the page does not show it.
3. If the project's scenarios have no links yet, propose them all at once, in a separate evolution. It
   changes neither the text of the scenarios nor the tests.

A link is a claim: Gigogne checks that the component exists, not that the test runs its code. When in
doubt, do not link. If a modified component has no scenario, tell the developer and offer to write one.

## For each evolution

If the map or the common language is missing, propose them first, even if the developer only asked for an
evolution. Once they are validated, commit them and go on with the developer's request: do not wait for
it to be repeated.

If it modifies a behaviour that has no scenario, start with "Behaviours without a scenario".

1. **Write the scenarios** on a new branch, in a `.feature` file, without coding, and link them to the
   components. Put it in `features/<domain>/` at the root, unless the project already has a folder for
   its scenarios, and add that folder to the map. A scenario describes what the user observes. It has a
   unique identifier: capital letters, a hyphen, a number.

   ```gherkin
   # language: en
   @billing.invoice
   Feature: Work out an invoice

     Rule: The discount applies from a given amount

       @INVOICE-1
       Scenario: The order reaches the amount
         Given a discount of [discount_rate = 10 %] from [discount_threshold = 100 €]
         When I invoice an order of 100 €
         Then the total is 90 €
   ```

   The first line names the language of the Gherkin keywords: `# language: fr` to write
   `Fonctionnalité` and `Scénario`.

   A value that comes from a variable is written `[name = value]`, with a space on each side of the
   equals sign and the exact name of the variable in the code. The page highlights these values when
   they change. Other values stay plain text. Do not invent names; if the variable does not exist yet,
   create it with this name.
2. **Write the intent** in `.gigogne/changes/<name>.json`: what the evolution brings, the scenarios it
   adds, modifies or removes, and the components of the map you expect to touch, tests included. The
   intent file itself does not count. A component to create is announced with its future identifier.

   In `work`, describe what you are going to do: at most five plain sentences, in the developer's words,
   without naming files, functions or libraries. The page shows them under the goal.

   ```json
   {
     "goal": "Grant a discount on large orders",
     "work": ["Work out the discount on each order.", "Show it on the invoice, above the total."],
     "scenarios": ["INVOICE-1"],
     "expected": ["billing.invoice"]
   }
   ```
3. **Present the evolution before coding**: commit, run `gigogne build main --plan`, send the page (see
   below), then wait for the developer's approval. Replace `main` with the starting branch. If the mental
   budget is exceeded, propose a split into smaller evolutions: the developer chooses. If the answer does
   not say which split is chosen, ask again: "perfect" is not enough. Once approved, the intent no longer
   changes.

   If the same modification is repeated in several places, or if the evolution mixes tidying up and new
   behaviour, propose **a separate refactor, then the evolution** to the developer, who chooses:
   - the refactor changes no scenario, and all of them still pass: show it before and after;
   - it has its own branch, its own intent, without scenarios, and it is merged before the evolution;
   - say what each step touches. If the evolution does not become smaller, do not propose it;
   - if no scenario protects the code to move, write those scenarios first.
4. **Code, one scenario at a time.** Each scenario has a test whose name contains the identifier, such as
   `INVOICE-1` or `test_invoice_1`. This test fails before your code and passes after. Once this test is
   written, open `.gigogne/skills/review-fidelity/SKILL.md` and compare it with its scenario: if they
   differ, correct the test, not the scenario.
5. **Update the map and the common language** if a domain, a component, a flow or a business word
   changes. If the map assigns functions, add each new one to it. Have any new word validated.
6. **Describe what you did** in `.gigogne/summaries/<name>.json`, with the name of the intent, and do not
   touch the intent. Same plain sentences as in `work`. In `not_done`, say honestly what was planned and is
   missing, or what you could not check; leave it empty if there is nothing. The page presents this text
   as your claim, not as a proof. If you change the code afterwards, update it.

   ```json
   {
     "done": ["The discount is worked out on each order and shown on the invoice."],
     "not_done": ["Orders already invoiced keep their former total."]
   }
   ```
7. **Commit, then run the tests** with a JUnit report. Do not add this report to Git.
8. **Generate the page**: `gigogne build main --tests report.xml`. Without a JUnit report, drop `--tests`
   and tell the developer that the page does not show the results.
9. **Run `gigogne check`.** If it fails, the map or a scenario no longer follows the code: fix it, commit,
   then go back to step 7. A validated scenario is only corrected with the developer's approval. A domain
   without a scenario is not an error.
10. **Send the page to the developer**, as explained below. Explain in one sentence each gap with the
   intent; do not rewrite it to make the gap disappear. Also explain each modified existing test and each
   unprotected component that the page reports. Summarise any change of the map, even small: domain,
   component, path, function or flow, with its reason. The developer decides to merge.

Before giving the page, `gigogne diff main` and `gigogne scenarios main` show in the terminal what it
contains. Explain in one sentence any change the developer does not expect.

## Giving the page to the developer

The developer is not always in front of the computer you work on. Before as well as after the code:

- **Send the file** `.gigogne/page.html`, if your tool can send a file. Give only its path if you cannot
  send a file.
- An image does not replace the page: the developer cannot open anything in it. You may add one, provided
  you redo it every time the page changes.

## Evolving the architecture

No tool knows whether a split is still right. Doubt a boundary when:

- the responsibility of a domain can no longer be told without an "and";
- two domains always change together;
- a word has two meanings in the same domain;
- Shared grows, or a file belongs nowhere;
- the map assigns functions, but the project has outgrown about five source files: propose to go back to
  whole files.

To find out why, open `.gigogne/skills/coupling-analysis/SKILL.md` and apply it to the domains in doubt
only.

1. **Propose** the change to the developer: the sign you saw, the current split, the one you propose, and
   what it costs. Then wait for approval. Not changing is a valid answer.
2. **Make it a separate evolution**, without changing any behaviour: the scenarios stay the same and their
   tests pass. Scenario identifiers do not change.
3. **Record the decision and its reason** where the project records its choices, otherwise in
   `.gigogne/decisions.md`.

## Forbidden

- Coding before the developer approves the presented evolution.
- Modifying or removing a validated scenario without asking.
- Removing, disabling or weakening a test to get it green.
- Adding a link only to make a warning disappear.
- Presenting as proven what no tool has verified.
- Pushing or merging without the developer's approval.
