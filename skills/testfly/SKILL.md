---
name: testfly
description: Write, update and run TestFly (testfly.dev) Java test-automation tests in this project — web UI, API, load, Cucumber and native mobile — including page objects, @MobileFind locators, testfly.yml settings and the TestFly Mobile Inspector. Use when a task mentions TestFly, io.testfly, BaseTest, BaseMobileTest, @MobileFind or testfly.yml.
argument-hint: "[feature, test class or goal]"
---

# TestFly (testfly.dev)

TestFly is a Java test-automation SDK for JDK 21 with TestNG, JUnit 5 and Cucumber. It drives
web, API, load and native mobile (incubating) tests from one runtime, with reporting built in.
Always check this project's `pom.xml` / `build.gradle` for the TestFly version in use.

```xml
<dependency>
    <groupId>io.github.hakanngul</groupId>
    <artifactId>testfly</artifactId>
    <version>2.0.0</version>
    <scope>test</scope>
</dependency>
```

Docs: https://testfly.dev/docs · configuration: https://testfly.dev/docs/configuration ·
mobile: https://testfly.dev/docs/mobile/getting-started

## Web tests

- **TestNG:** `public class LoginTest extends io.testfly.test.BaseTest` with `@Test` methods.
- **JUnit 5:** `class LoginTest extends io.testfly.junit5.BaseJUnit5Test` with `@Test` methods.
- `BaseTest` / `BaseJUnit5Test` manage driver setup and teardown; do not start or quit WebDriver
  yourself. `open(url)` navigates, `getByRole/getByLabel/getByText/getByTestId/getByPlaceholder/
  getByAltText/getByTitle(...)` are semantic locators, and `assertThat(locator)` /
  `assertThatPage()` are web-first (auto-waiting) assertions.
- Use `step("…")` to label steps in the report; `expect(...)` is the mobile/mobile-style retrying
  assertion.

```java
public class LoginTest extends BaseTest {
    @Test
    public void signsIn() {
        open("https://example.com/login");
        getByLabel("Username").type("standard_user");
        getByLabel("Password").type("secret_sauce");
        getByRole(Role.BUTTON, "Sign in").click();
        assertThatPage().urlContains("/dashboard");
    }
}
```

### AI helpers (opt-in)

`act("Log in and add a product to the cart")` compiles a plain-English goal into Selenium steps
and freezes it in `.testfly/action-cache.json` for 0 ms replays. `assertThatPage().satisfiesAi("…")`
and `assertThatPage().violatesAi("…")` are semantic DOM assertions. They need an AI provider
configured under `ai:` in `testfly.yml`.

## API tests

Extend `io.testfly.test.BaseApiTest` (runs without a browser) and build requests with `ApiClient`:

```java
ApiClient.get("/health").send().assertStatus(200).assertJson("$.status", "UP");
ApiClient.post("/users").body(Map.of("name", "Ada")).send().assertStatus(201);
```

Base URL comes from `api.baseUrl` (or `api.baseUrls.<name>` with `ApiClient.toService("<name>")`),
or pass it with `ApiClient.to("https://host")`.

## Cucumber

- Runner: extend `io.testfly.cucumber.BaseCucumberTest` with `@CucumberOptions` (`glue` includes
  `io.testfly.cucumber`; plugin `io.testfly.cucumber.CucumberStepLogger`) and override
  `scenarios()` with `@DataProvider(parallel = true)` for parallel scenarios.
- Steps: extend `io.testfly.cucumber.BaseCucumberSteps`; `ctx()` is the `ScenarioContext`,
  `step("…")` logs a step.

## Mobile (incubating, through mobilecli)

Native Android/iOS tests use [mobilecli](https://github.com/mobile-next/mobilecli) (no Appium):
`npm install -g mobilecli`, start it with `mobilecli server start` (TestFly starts it when
`mobile.autoStartServer: true`), boot a simulator/emulator, on iOS install the agent once with
`mobilecli agent install --device <udid>`.

- Test class: `extends io.testfly.mobile.BaseMobileTest` (TestNG) — gives `device()`, `screen()`,
  `expect(locator)`, `step(…)`. Select platform with a profile: `-Dtestfly.profile=android|ios`
  (files `testfly-android.yml` / `testfly-ios.yml`) or `@MobileTest(platform = MobilePlatform.IOS)`.
- Page object: `extends io.testfly.mobile.MobilePage`, annotate `MobileLocator` fields with
  `@MobileFind(android = "…", ios = "…")`; actions (`tap()`, `fill("…")`, `setChecked(true)`,
  `scrollIntoView()`, `getText()`) auto-wait. `expect(locator).toBeVisible()/toBeChecked()/…`.
- Selector syntax (same as the Mobile Inspector's TestFly selectors): `id=…`, `accessibility=…`,
  `text=…`, `label=…`, `placeholder=…`, `type=…`, `role=button;name=Go`, `xpath=…`, `chain=…`,
  `predicate=…`, or a bare id/testid. `screen().getByTestId("…")` etc. also work.
- Pick and verify selectors with the **TestFly Mobile Inspector** tool window (TestFly: Open
  Mobile Inspector): screenshot, `@eN` tree, ranked selectors with match counts and Record mode.
  Open `testfly.yml` with `mobile:` settings (see https://testfly.dev/docs/mobile/configuration).

## Configuration (`testfly.yml`, usually under `src/test/resources/`)

Single YAML file, environment profiles with `-Dtestfly.profile=<name>`, `${ENV_VAR}` placeholders
and `.env` support. Key blocks: `browser`, `execution` (`mode`, `baseUrl`), `timeouts`, `api`,
`mobile`, `ai`, `reporting`. Never commit real credentials or device ids — use environment
variables.

## Running and reports

- Maven: `mvn test`, filter with `-Dtest=LoginTest` or `-Dgroups=smoke`; Cucumber:
  `-Dcucumber.filter.tags="@smoke"` and `-Dcucumber.features=…`.
- Gradle: `./gradlew test --tests "*LoginTest"`.
- Reports land under `target/` (TestFly HTML dashboard, `junit-xml`, optional Allure) — see
  https://testfly.dev/docs/reporting/junit-xml and https://testfly.dev/docs/reporting/allure.
- Migrating from Selenium+TestNG or Playwright:
  https://testfly.dev/docs/migration/from-selenium-testng ·
  https://testfly.dev/docs/migration/from-playwright
