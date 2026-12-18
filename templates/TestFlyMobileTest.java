package $PACKAGE$;

import io.testfly.mobile.BaseMobileTest;
import io.testfly.mobile.MobileFind;
import io.testfly.mobile.MobileLocator;
import org.testng.annotations.Test;

/**
 * TestFly mobile test. {@link BaseMobileTest} opens the device from the active profile
 * ({@code -Dtestfly.profile=android} / {@code ios}) before each test and closes it afterwards;
 * it brings {@code screen()}, {@code device()}, {@code expect(...)} and {@code step(...)}.
 * Needs mobilecli (https://github.com/mobile-next/mobilecli) and a booted device.
 *
 * <p>Docs: https://testfly.dev/docs
 */
public class $NAME$ extends BaseMobileTest {

    @MobileFind(android = "com.example.app:id/tvTitle", ios = "text=Welcome")
    private MobileLocator title;

    @Test
    public void opensOnTheFirstScreen() {
        step("The app opens on its first screen");
        expect(title).toBeVisible();
    }
}
