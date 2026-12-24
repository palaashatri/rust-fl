/**
 * A comment with <b>markup</b> and a http://www.example.com link.
 * @author foo
 */
public class Demo {

	private int count = 42; // TODO: rename

	/* A block
	 * comment. */
	@Override
	public String foo(String s, int n) {
		if (count > n && s != null) {
			return "text" + 'c' + count + 0x1F;
		}
		int sum = 0;
		for (int i = 0; i < count; i++) {
			sum += count;
		}
		return "sum: " + sum + "\t";
	}
}
