use super::*;

impl SkyReceiptFact {
    pub fn body(self) -> ApparentBody {
        self.body
    }

    pub fn kind(self) -> SkyFactKind {
        self.kind
    }

    pub fn span(self) -> SkyFactSpan {
        self.span
    }

    pub fn calculation_model(self) -> Option<Model> {
        self.calculation_model
    }
}
