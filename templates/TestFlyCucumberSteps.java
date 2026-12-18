package $PACKAGE$;

import io.cucumber.java.en.Given;
import io.cucumber.java.en.Then;
import io.cucumber.java.en.When;
import io.testfly.cucumber.BaseCucumberSteps;
import io.testfly.locator.Role;

/**
 * TestFly Cucumber step definitions. {@link BaseCucumberSteps} brings the scenario context,
 * step logging, web-first assertions and semantic locators.
 *
 * <p>Docs: https://testfly.dev/docs
 */
public class $NAME$ extends BaseCucumberSteps {

    @Given("the customer is on the login page")
    public void theCustomerIsOnTheLoginPage() {
        step("Open the login page");
        open("https://example.com/login");
    }

    @When("the customer signs in as {string}")
    public void theCustomerSignsInAs(String username) {
        getByLabel("Username").type(username);
        getByLabel("Password").type("secret_sauce");
        getByRole(Role.BUTTON, "Sign in").click();
    }

    @Then("the catalogue is shown")
    public void theCatalogueIsShown() {
        assertThatPage().urlContains("/inventory");
    }
}
