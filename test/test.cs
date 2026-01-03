using System;
using System.Collections.Generic;

public class Things
{
    private Dictionary<int, string> items = new Dictionary<int, string> {
        { 1, "Item One" },
        { 2, "Item Two" },
        { 3, "Item Three" }
    };

    public Things()
    {
    }

    public void DoSomething()
    {
        foreach (var item in items)
        {
            Console.WriteLine($"Key: {item.Key}, Value: {item.Value}");
        }
    }
}

class Program
{
    static void Main(string[] args)
    {
        var things = new Things();
        things.DoSomething();
    }
}
