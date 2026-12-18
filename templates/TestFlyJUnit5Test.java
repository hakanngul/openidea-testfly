package $PACKAGE$;

import io.testfly.junit5.BaseJUnit5Test;
import io.testfly.locator.Role;
import org.junit.jupiter.api.DisplayName;
import org.junit.jupiter.api.Tag;
import org.junit.jupiter.api.Test;

/**
 * TestFly JUnit 5 test. {@link BaseJUnit5Test} registers TestFly's JUnit 5 extension and brings
 * the browser lifecycle, semantic locators, web-first assertions and the TestFly HTML report.
 *
 * <p>Docs: https://testfly.dev/docs
 */
@DisplayName("$NAME$")
class $NAME$ extends BaseJUnit5Test {

    @Test
    @Tag("smoke")
    @DisplayName("Signs in and lands on the dashboard")
    void signsInAndLandsOnTheDashboard() {
        open("https://example.com/login");

        getByLabel("Username").type("standard_user");
        getByLabel("Password").type("secret_sauce");
        getByRole(Role.BUTTON, "Sign in").click();

        assertThatPage().urlContains("/dashboard");
    }
}
