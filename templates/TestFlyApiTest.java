package $PACKAGE$;

import io.testfly.client.ApiAuth;
import io.testfly.client.ApiClient;
import io.testfly.test.BaseApiTest;
import org.testng.annotations.Test;

import java.util.Map;

/**
 * TestFly API test. {@link BaseApiTest} runs the test without a browser; ApiClient builds the
 * request, sends it and answers with status, header, JSON-path and JSON-schema assertions.
 * Set {@code api.baseUrl} in testfly.yml (or use {@code ApiClient.to("https://host")}).
 *
 * <p>Docs: https://testfly.dev/docs
 */
public class $NAME$ extends BaseApiTest {

    @Test(groups = {"api"})
    public void healthIsUp() {
        ApiClient.get("/health").send()
                .assertStatus(200)
                .assertJson("$.status", "UP");
    }

    @Test(groups = {"api"})
    public void createsAUser() {
        ApiClient.post("/users")
                .auth(ApiAuth.bearerToken(System.getenv("API_TOKEN")))
                .body(Map.of("name", "Ada Lovelace", "email", "ada@example.test"))
                .send()
                .assertStatus(201)
                .assertJson("$.name", "Ada Lovelace")
                .assertSchema("schemas/user.schema.json");
    }
}
