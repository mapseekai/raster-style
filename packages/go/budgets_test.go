package rasterstyle

import (
	"strings"
	"testing"
)

const budgetExtension = "https://example.test/budgets/v1/schema.json"

func TestDocumentNodeBudget(t *testing.T) {
	// 14 nodes besides the array items. Normalization adds gamma.channels.
	for _, n := range []int{maxNodes - 15, maxNodes - 14, maxNodes - 13} {
		raw := `{"version":"3.0","renderer":{"type":"gray","bidx":[1]},"effects":{"color_formula":[{"op":"gamma","value":1}]},"extensions":["` + budgetExtension + `"],"vendor":[` + strings.Repeat("0,", n-1) + `0]}`
		style, err := ParseJSON([]byte(raw))
		if n == maxNodes-15 {
			if err != nil {
				t.Fatal(err)
			}
			if _, err := ParseJSON(style.JSON()); err != nil {
				t.Fatal(err)
			}
		} else {
			assertCode(t, err, "E_LIMIT")
		}
	}
}

func TestQueryDocumentBudget(t *testing.T) {
	codec, err := NewCodec(Options{MaxQueryBytes: 3000000})
	if err != nil {
		t.Fatal(err)
	}
	for _, n := range []int{maxNodes - 9, maxNodes - 8} {
		query := "version=3.0&type=gray&bidx=1&extensions=%5B%22" + budgetExtension + "%22%5D&extension_fields=%7B%22vendor%22%3A%5B" + strings.Repeat("0%2C", n-1) + "0%5D%7D"
		_, err := DecodeQuery(query)
		assertCode(t, err, "E_LIMIT")
		style, err := codec.DecodeQuery(query)
		if n == maxNodes-9 {
			if err != nil {
				t.Fatal(err)
			}
			if _, err := ParseJSON(style.JSON()); err != nil {
				t.Fatal(err)
			}
		} else {
			assertCode(t, err, "E_LIMIT")
		}
	}
}

func TestQueryBudgetBeforeExpressionTrimming(t *testing.T) {
	codec, err := NewCodec(Options{MaxQueryBytes: 3000000})
	if err != nil {
		t.Fatal(err)
	}
	empty := `{"version":"3.0","renderer":{"type":"gray","expression":"b1"},"extensions":["` + budgetExtension + `"],"vendor":""}`
	padding := strings.Repeat("x", MaxJSONBytes-len(empty))
	query := "version=3.0&type=gray&expression=b1&extensions=%5B%22" + budgetExtension + "%22%5D&extension_fields=%7B%22vendor%22%3A%22" + padding + "%22%7D"
	style, err := codec.DecodeQuery(query)
	if err != nil {
		t.Fatal(err)
	}
	if len(style.JSON()) != MaxJSONBytes {
		t.Fatal("expected an exact-size document")
	}
	_, err = codec.DecodeQuery(strings.Replace(query, "expression=b1", "expression=%20b1", 1))
	assertCode(t, err, "E_LIMIT")
}
