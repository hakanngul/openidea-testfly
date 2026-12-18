package $PACKAGE$;

import io.cucumber.testng.CucumberOptions;
import io.testfly.cucumber.BaseCucumberTest;
import org.testng.annotations.DataProvider;

/**
 * TestFly Cucumber runner. {@link BaseCucumberTest} registers TestFly's TestNG listeners and
 * {@code io.testfly.cucumber} in {@code glue} brings in the browser-per-scenario hooks,
 * screenshots on failure, soft-assertion flush and the step logger.
 *
 * <p>Run with Maven: {@code mvn test -Dtest=$NAME$ -Dcucumber.filter.tags="@smoke"}
 * Docs: https://testfly.dev/docs
 */
@CucumberOptions(
        features = "src/test/resources/features",
        glue = {"$PACKAGE$", "io.testfly.cucumber"},
        plugin = {
                "pretty",
                "io.testfly.cucumber.CucumberStepLogger",
                "html:target/cucumber-reports/cucumber.html",
                "json:target/cucumber-reports/cucumber.json"
        })
public class $NAME$ extends BaseCucumberTest {

    @Override
    @DataProvider(parallel = true)
    public Object[][] scenarios() {
        return super.scenarios();
    }
}
