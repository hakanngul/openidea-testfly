package $PACKAGE$;

import io.testfly.mobile.MobileFind;
import io.testfly.mobile.MobileLocator;
import io.testfly.mobile.MobilePage;
import io.testfly.mobile.MobileScreen;

/**
 * $NAME$: a TestFly mobile page object (Android and iOS in one class). Pick selectors in the
 * TestFly Mobile Inspector (TestFly: Open Mobile Inspector), copy the ranked selector and paste
 * it into {@code @MobileFind(android = "…", ios = "…")}.
 *
 * <p>Docs: https://testfly.dev/docs
 */
public class $NAME$ extends MobilePage {

    @MobileFind(android = "com.example.app:id/tvTitle", ios = "text=Welcome")
    private MobileLocator title;

    @MobileFind(android = "com.example.app:id/btnSignIn", ios = "role=button;name=Sign In")
    private MobileLocator signIn;

    public $NAME$() {
    }

    public $NAME$(MobileScreen screen) {
        super(screen);
    }

    public $NAME$ tapSignIn() {
        signIn.tap();
        return this;
    }

    public void shouldBeShown() {
        expect(title).toBeVisible();
    }
}
