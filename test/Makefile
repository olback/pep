all: test_x86.exe test_x64.exe

test_x86.exe: test.cs
	csc test.cs -platform:x86 -out:test_x86.exe

test_x64.exe: test.cs
	csc test.cs -platform:x64 -out:test_x64.exe

clean:
	rm -f test_x86.exe test_x64.exe
