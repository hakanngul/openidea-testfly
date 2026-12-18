package $PACKAGE$;

import io.testfly.locator.Role;
import io.testfly.test.BaseTest;
import org.testng.annotations.Test;

/**
 * TestFly TestNG test. {@link BaseTest} brings the browser lifecycle, semantic locators,
 * web-first assertions (assertThat / assertThatPage) and the TestFly HTML report.
 *
 * <p>Docs: https://testfly.dev/docs
 */
public class $NAME$ extends BaseTest {

    @Test(groups = {"smoke"}, description = "Signs in and lands on the dashboard")
    public void signsInAndLandsOnTheDashboard() {
        open("https://example.com/login");

        getByLabel("Username").type("standard_user");
        getByLabel("Password").type("secret_sauce");
        getByRole(Role.BUTTON, "Sign in").click();

        assertThatPage().urlContains("/dashboard");
    }
}
